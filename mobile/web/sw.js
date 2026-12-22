const cacheName = "kestrel-shell-1";
const assets = ["/", "/app.css", "/app.js", "/manifest.webmanifest", "/logo-mark-192.png", "/logo-mark-512.png"];
self.addEventListener("install", e => e.waitUntil(caches.open(cacheName).then(c => c.addAll(assets))));
self.addEventListener("fetch", e => {
  const url = new URL(e.request.url);
  if (url.origin === location.origin && assets.includes(url.pathname) && e.request.method === "GET")
    e.respondWith(caches.open(cacheName).then(c => c.match(url.pathname)).then(r => r || fetch(e.request)));
});
