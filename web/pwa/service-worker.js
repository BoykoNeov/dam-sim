// DamSim offline service worker (multi-file PWA bundle).
// Network first, so a new release is picked up as soon as the browser is
// online; the cached copy is only used when the network is not available.
// Change CACHE when the list of files changes: old caches are then deleted.
const CACHE = "damsim-v2";
const FILES = ["../index.html", "../style.css", "../app.js", "../pkg/dam_core.wasm"];
self.addEventListener("install", e => {
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES)));
  self.skipWaiting();
});
self.addEventListener("activate", e => e.waitUntil((async () => {
  for (const key of await caches.keys())
    if (key.startsWith("damsim-") && key !== CACHE) await caches.delete(key);
  await clients.claim();
})()));
self.addEventListener("fetch", e => {
  const url = new URL(e.request.url);
  if (e.request.method !== "GET" || url.origin !== location.origin) return;
  e.respondWith((async () => {
    try {
      const fresh = await fetch(e.request);
      if (fresh.ok) (await caches.open(CACHE)).put(e.request, fresh.clone());
      return fresh;
    } catch (err) {
      const hit = await caches.match(e.request, { ignoreSearch: true })
        || (e.request.mode === "navigate" && await caches.match("../index.html"));
      if (hit) return hit;
      throw err;
    }
  })());
});
