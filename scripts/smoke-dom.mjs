// Static DOM smoke test: every $("id") referenced in app.js must exist in
// index.html, and every data-* lab button group must have a handler.
import { readFileSync } from "node:fs";
const html = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const src = readFileSync(new URL("../web/app.js", import.meta.url), "utf8");
let checks = 0, failures = 0;
const ids = new Set([...html.matchAll(/id="([^"]+)"/g)].map(m => m[1]));
for (const m of src.matchAll(/\$\("([A-Za-z0-9_-]+)"\)/g)) {
  checks++;
  if (!ids.has(m[1])) { failures++; console.error(`missing #${m[1]}`); }
}
const groups = new Set([...html.matchAll(/data-([a-z]+)=/g)].map(m => m[1]));
for (const g of groups) {
  checks++;
  if (!src.includes(`[data-${g}]`)) {
    failures++; console.error(`no handler for [data-${g}]`);
  }
}
const check = (ok, message) => { checks++; if (!ok) { failures++; console.error(message); } };
const repeated = list => [...new Set(list.filter((v, i) => list.indexOf(v) !== i))];

// Repeated ids, top-level functions or default inputs silently shadow each
// other: the first lab then stops working without any error.
const staticIds = [...html.matchAll(/\sid="([^"]+)"/g)].map(m => m[1]);
check(!repeated(staticIds).length, `repeated ids: ${repeated(staticIds)}`);
const functions = [...src.matchAll(/^(?:async )?function (\w+)/gm)].map(m => m[1]);
check(!repeated(functions).length, `repeated functions: ${repeated(functions)}`);
const defaultsText = src.slice(src.indexOf("const DEFAULTS = {"),
  src.indexOf("};", src.indexOf("const DEFAULTS = {"))).replace(/\/\/.*$/gm, "");
const keys = [...defaultsText.matchAll(/(?:^|[{,\s])([A-Za-z_]\w*)\s*:/g)].map(m => m[1]);
check(keys.length > 300, `only ${keys.length} DEFAULTS keys found`);
check(!repeated(keys).length, `repeated DEFAULTS keys: ${repeated(keys)}`);

// Every lab input slot the core reads must be written by the page.
const core = readFileSync(new URL("../crates/dam-core/src/wasm.rs", import.meta.url), "utf8");
const read = new Set([...core.matchAll(/\bi\[(\d+)\]/g)].map(m => +m[1]).filter(n => n >= 711));
const literal = name => {
  const start = src.indexOf(`const ${name} = `) + `const ${name} = `.length;
  return Function(`return (${src.slice(start, src.indexOf(";\n", start))})`)();
};
const written = new Set([
  ...literal("LAB_SEQ").map((_, i) => 711 + i),
  ...Object.keys(literal("LAB_KEYS")).map(Number),
  ...Object.keys(literal("LAB_FIXED")).map(Number),
  ...[...src.matchAll(/mem\[\s*inp\s*\+\s*(\d+)\s*\]\s*=/g)].map(m => +m[1]),
]);
// Runs written in a loop: mem[inp + START + i].
const runs = [...src.matchAll(/mem\[\s*inp\s*\+\s*(\d+)\s*\+\s*[ik]\s*\]\s*=/g)].map(m => +m[1]);
const inRun = n => runs.some(start => n >= start && n < start + 5 || start === 1156 && n < 1216 && n >= 1156
  || start === 1143 && n >= 1143 && n < 1155 || start === 1223 && n >= 1223 && n < 1233
  || start === 1124 && n >= 1124 && n < 1136 || start === 1253 && n === 1258);
for (const n of read) check(written.has(n) || inRun(n), `core reads input ${n}, page never writes it`);

// The background solver copies the core's buffers and runs every wall analysis.
for (const [page, rust] of [["CORE_INPUTS", "IN_LEN"], ["CORE_OUTPUTS", "OUT_LEN"]])
  check(src.match(new RegExp(`${page} = (\\d+)`))?.[1] === core.match(new RegExp(`const ${rust}: usize = (\\d+)`))?.[1],
    `${page} in app.js differs from ${rust} in wasm.rs`);
check(!/labCall\(|wasm\.dam_wall/.test(src.slice(src.indexOf("(function wallFrontier"), src.indexOf("(function navigation"))),
  "a 3D-wall card solves on the page instead of in the background");

console.log(`smoke-dom: ${checks} checks, ${failures} failures`);
process.exit(failures ? 1 : 0);
