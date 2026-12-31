// Finds lab outputs that are typed-in constants rather than calculations.
//
//   node scripts/audit-labs.mjs           list them and update web/app.js
//   node scripts/audit-labs.mjs --check   fail if web/app.js is out of date
//   node scripts/audit-labs.mjs --all     also run labs without literals: lists
//                                         every constant and crash (~4 min)
//
// An output counts as "fixed" when it never changes while every input is
// varied AND the Rust source assigns it a literal number. The page marks
// those with a dagger. Outputs that are constant because they are calculated
// from bundled records are listed with --all but not marked.
// An assumption that other results are calculated from is a named constant in
// the source (ROAD_CAPACITY_VPH) and is called "assumed" on the page. Those are
// listed on every run. A result must never be stored as one.
import fs from "node:fs";
import { Worker, isMainThread, parentPort } from "node:worker_threads";
import { fileURLToPath } from "node:url";

const root = new URL("..", import.meta.url);
const read = p => fs.readFileSync(new URL(p, root), "utf8");
const module = new WebAssembly.Module(fs.readFileSync(new URL("web/pkg/dam_core.wasm", root)));
// Input values the page sends, recorded from a run through every button.
const inputs = JSON.parse(read("scripts/lab-inputs.json"));
const names = WebAssembly.Module.exports(module)
  .filter(e => e.kind === "function" && /^dam_/.test(e.name) && !/_ptr$/.test(e.name))
  .map(e => e.name);
// The earthquake outputs of the wall are zero unless its time history is on.
const SWITCH_ON = { dam_wall3d: { 1463: 1 } };
const EMPTY = -7.123e77, FIRST = 120, COUNT = 60;

function worker() {
  let ex, inp, outp;
  const start = () => {
    ex = new WebAssembly.Instance(module, {}).exports;
    inp = ex.dam_input_ptr() / 8;
    outp = ex.dam_output_ptr() / 8;
  };
  start();
  let seed = 1;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const run = (name, x) => {
    const mem = new Float64Array(ex.memory.buffer);
    mem.set(x, inp);
    mem.fill(0, outp, outp + 300);
    mem.fill(EMPTY, outp + FIRST, outp + FIRST + COUNT);
    ex[name]();
    return Array.from(new Float64Array(ex.memory.buffer).slice(outp + FIRST, outp + FIRST + COUNT));
  };
  // Switches are flipped, small whole numbers stepped, the rest scaled.
  const vary = v => v === 0 ? (rnd() < 0.15 ? 1 : 0)
    : v === 1 ? (rnd() < 0.25 ? 0 : rnd() < 0.4 ? rnd() : 1)
    : Number.isInteger(v) && v > 0 && v <= 6 ? Math.max(0, v + Math.floor(rnd() * 3) - 1)
    : v * (0.6 + 0.8 * rnd());
  parentPort.on("message", name => {
    seed = 12345;
    let traps = 0, samples = 0, first;
    const base = Object.assign([...inputs], SWITCH_ON[name]);
    try { first = run(name, base); } catch (e) {
      start();
      parentPort.postMessage({ name, values: {}, fixed: [], samples, traps: 1 });
      return;
    }
    const written = [...first.keys()].filter(i => first[i] !== EMPTY);
    const fixed = new Set(written), t0 = Date.now();
    for (let k = 0; k < 10 && fixed.size && (samples < 1 || Date.now() - t0 < 300); k++) {
      try {
        const o = run(name, base.map((v, i) => SWITCH_ON[name]?.[i] ?? vary(v)));
        samples++;
        for (const i of [...fixed]) if (o[i] !== first[i]) fixed.delete(i);
      } catch (e) { traps++; start(); if (traps > 3) break; }
    }
    parentPort.postMessage({ name, samples, traps, fixed: [...fixed].map(i => i + FIRST),
      values: Object.fromEntries(written.map(i => [i + FIRST, first[i]])) });
  });
  parentPort.postMessage({});
}

// ---------- Which fixed outputs are literals in the source ----------
// A number, or arithmetic on numbers only.
const ONE = "-?\\(*\\d[\\d_.]*(?:e-?\\d+)?\\)*";
const NUM = `${ONE}(?:\\s*[-+*/]\\s*${ONE})*`;
// Records and published values: constants on purpose, so not marked.
const REFERENCE = /real|published|python|avg_twh|extremes/;
function sourceReader() {
  const dir = new URL("crates/dam-core/src/", root);
  const fns = {};
  for (const f of fs.readdirSync(dir)) {
    if (f === "wasm.rs") continue;
    for (const m of read("crates/dam-core/src/" + f).matchAll(/\n(?:pub )?fn (\w+)[^{;]*\{[\s\S]*?\n\}/g)) {
      (fns[m[1]] ??= []).push(m[0]);
    }
  }
  const wasm = read("crates/dam-core/src/wasm.rs"), bodies = {};
  for (const m of wasm.matchAll(/wall_lab!\((dam_\w+),[\s\S]*?\n\}\);/g)) bodies[m[1]] = m[0];
  for (const part of wasm.split("#[no_mangle]").slice(1)) {
    const n = part.match(/fn (dam_\w+)/);
    if (n) bodies[n[1]] = part.split("\nwall_lab!")[0];
  }
  // Comma-separated items of the first bracket after `from`.
  const items = (s, from) => {
    const out = [""];
    let depth = 0;
    for (let i = s.indexOf("[", from); i < s.length; i++) {
      const c = s[i];
      if ("([{".includes(c) && depth++ === 0) continue;
      if (")]}".includes(c) && --depth === 0) break;
      if (c === "," && depth === 1) out.push(""); else out[out.length - 1] += c;
    }
    return out.map(x => x.replace(/\/\/[^\n]*/g, "").trim()).filter(Boolean);
  };
  return function expression(name, index) {
    const b = bodies[name] ?? "";
    const code = [...b.matchAll(/(\w+)\(/g)].flatMap(m => fns[m[1]] ?? []).join("\n");
    let e = b.match(new RegExp(`b\\[${index}\\]\\s*=\\s*([^;]+);`))?.[1];
    if (!e) {
      for (const m of b.matchAll(/b\[(\d+)\.\.(\d+)\]\s*\.copy_from_slice\(&(\w+\.\w+)\)/g)) {
        if (index >= +m[1] && index < +m[2]) e = `${m[3]}[${index - m[1]}]`;
      }
    }
    if (!e) {
      const list = b.search(/vec!\[|= \[|in \[/);
      if (list >= 0) e = items(b, list)[index - FIRST];
    }
    if (!e) return { e: "?", literal: false };
    if (new RegExp(`^${NUM}$`).test(e.trim())) return { e, literal: true };
    const field = e.match(/\.([a-z_]\w*)(?:\[(\d+)\])?/);
    if (!field || REFERENCE.test(e)) return { e, literal: false };
    const [, f, at] = field;
    const literal = text => at !== undefined && /^\[/.test(text)
      ? new RegExp(`^${NUM}$`).test(items(text, 0)[+at] ?? "")
      : new RegExp(`^${NUM}\\s*[,}\\n;]`).test(text);
    const named = text => /^(?:\w+::)*[A-Z][A-Z0-9_]{3,}\b/.test(text);
    let assumed = false;
    const uses = [...code.matchAll(new RegExp(`\\b${f}(:\\s*|,|\\s*\\})`, "g"))];
    const hit = uses.some(u => {
      const rest = u[1].startsWith(":") ? code.slice(u.index + u[0].length) : f + ",";
      if (/^f64|^\[f64|^bool/.test(rest)) return false;
      if (literal(rest)) return true;
      assumed ||= named(rest);
      const v = rest.match(/^(\w+)\s*[,}\n]/)?.[1];
      if (!v) return false;
      const lets = [...code.matchAll(new RegExp(`let (?:mut )?${v}(?:: \\w+)? = `, "g"))];
      if (lets.length !== 1 || /let mut/.test(lets[0][0])) return false;
      const value = code.slice(lets[0].index + lets[0][0].length);
      assumed ||= named(value);
      return literal(value);
    });
    return { e, literal: hit, assumed };
  };
}

async function main() {
  const expression = sourceReader(), all = process.argv.includes("--all");
  // Assumptions are listed on every run, so labs that hold one always run.
  const candidate = name => Array.from({ length: COUNT }, (_, k) => k + FIRST)
    .some(i => { const x = expression(name, i); return x.literal || x.assumed; });
  // The slow 3D-wall labs come last in the core; start with them.
  const results = [], queue = names.filter(n => all || candidate(n)).reverse();
  await Promise.all(Array.from({ length: 4 }, () => new Promise((resolve, reject) => {
    const w = new Worker(fileURLToPath(import.meta.url));
    w.on("error", reject);
    w.on("message", m => {
      if (m.name) results.push(m);
      if (queue.length) w.postMessage(queue.shift());
      else { w.terminate(); resolve(); }
    });
  })));
  results.sort((a, b) => a.name < b.name ? -1 : 1);
  const table = {}, constant = [], assumptions = [];
  let outputs = 0;
  for (const r of results) {
    outputs += Object.keys(r.values).length;
    for (const i of r.fixed) {
      const x = expression(r.name, i);
      if (x.literal) (table[r.name] ??= []).push(i);
      else if (x.assumed) assumptions.push(`${r.name}[${i}] = ${+r.values[i].toPrecision(4)}`);
      else constant.push(`${r.name}[${i}] ${x.e.slice(0, 40)} = ${+r.values[i].toPrecision(4)}`);
    }
  }
  const marked = Object.values(table).flat().length;
  console.log(`${names.length} labs, ${results.length} run, ${outputs} outputs: ${marked} typed-in, ` +
    `${assumptions.length} assumptions, ${constant.length} constant for other reasons, ` +
    `${outputs - marked - assumptions.length - constant.length} respond to inputs`);
  console.log("assumptions:", assumptions.join(", "));
  const traps = results.filter(r => r.traps).map(r => `${r.name} (${r.traps})`);
  if (traps.length) console.log("labs that crashed on some input:", traps.join(", "));
  if (all) console.log(constant.join("\n"));

  const text = "const FIXED_OUTPUTS = {\n" + Object.entries(table)
    .map(([k, v]) => `  ${k}: [${v}],`).join("\n") + "\n};\n";
  const app = read("web/app.js");
  const block = /const FIXED_OUTPUTS = \{[\s\S]*?\n\};\n/;
  const same = app.match(block)?.[0] === text;
  if (process.argv.includes("--check")) {
    console.log(same ? "labels up to date" : "web/app.js labels are out of date: run scripts/audit-labs.mjs");
    process.exitCode = same && !traps.length ? 0 : 1;
  } else if (!same) {
    fs.writeFileSync(new URL("web/app.js", root), app.replace(block, () => text));
    console.log("web/app.js updated");
  }
}

if (isMainThread) await main(); else worker();
