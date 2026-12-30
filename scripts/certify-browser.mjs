#!/usr/bin/env node
// Browser certification harness. Uses Playwright when installed
// (CI installs it); locally it reports the missing dependency
// precisely instead of pretending a browser check ran.
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const target = process.argv[2] || "dist/index.html";
const outDir = process.argv[3] || "dist/certification";
mkdirSync(outDir, { recursive: true });

let chromium;
try {
  ({ chromium } = await import("playwright"));
} catch {
  const report = {
    status: "not-run",
    reason: "playwright is not installed; run npm i -D playwright && npx playwright install chromium",
    target,
  };
  writeFileSync(`${outDir}/browser-certification.json`,
    JSON.stringify(report, null, 2));
  console.error(report.reason);
  process.exit(2);
}

const browsers = [];
try {
  const { firefox, webkit } = await import("playwright");
  browsers.push(["chromium", chromium], ["firefox", firefox],
    ["webkit", webkit]);
} catch {
  browsers.push(["chromium", chromium]);
}

const url = target.startsWith("http")
  ? target : pathToFileURL(target).href;
const results = [];
for (const [name, engine] of browsers) {
  const browser = await engine.launch();
  const page = await browser.newPage({
    viewport: { width: 1280, height: 900 },
  });
  const errors = [];
  page.on("pageerror", error => errors.push(String(error)));
  page.on("console", message => {
    if (message.type() === "error") errors.push(message.text());
  });
  await page.goto(url, { waitUntil: "networkidle", timeout: 60000 });
  await page.waitForTimeout(1500);
  const checks = await page.evaluate(() => ({
    title: document.title,
    wasm: typeof WebAssembly === "object",
    decompressionStream: typeof DecompressionStream === "function",
    webgl: !!document.createElement("canvas").getContext("webgl"),
    worker: typeof Worker === "function",
    serviceWorker: "serviceWorker" in navigator,
    cards: document.querySelectorAll(".card").length,
    buttons: document.querySelectorAll("button").length,
  }));
  await page.screenshot({ path: `${outDir}/${name}.png`, fullPage: false });
  results.push({ browser: name, checks, errors });
  await browser.close();
}
const report = {
  status: results.every(r => r.errors.length === 0) ? "pass" : "fail",
  generatedAt: new Date().toISOString(), target, results,
};
writeFileSync(`${outDir}/browser-certification.json`,
  JSON.stringify(report, null, 2));
console.log(`browser certification: ${report.status} (${results.length} engines)`);
if (report.status !== "pass") process.exit(1);
