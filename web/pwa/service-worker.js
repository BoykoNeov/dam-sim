// DamSim offline service worker (multi-file PWA bundle).
const CACHE = "damsim-v1";
self.addEventListener("install", e => {
  e.waitUntil(caches.open(CACHE).then(c =>
    c.addAll(["../index.html", "../style.css", "../app.js"])));
  self.skipWaiting();
});
self.addEventListener("activate", e => e.waitUntil(clients.claim()));
self.addEventListener("fetch", e => {
  e.respondWith(caches.match(e.request).then(hit =>
    hit || fetch(e.request)));
});
