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
console.log(`smoke-dom: ${checks} checks, ${failures} failures`);
process.exit(failures ? 1 : 0);
