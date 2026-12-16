const CACHE = 'pca-v8-1';
const CORE = ['./', 'index.html', 'assets/hero-arena.jpg', 'assets/community-banner.jpg', 'assets/mascot.jpg', 'assets/arena_core.wasm', 'manifest.webmanifest'];
self.addEventListener('install', e => {
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(CORE)).then(() => self.skipWaiting()));
});
self.addEventListener('activate', e => {
  e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== CACHE).map(k => caches.delete(k)))).then(() => self.clients.claim()));
});
self.addEventListener('fetch', e => {
  if (e.request.method !== 'GET') return;
  e.respondWith(
    fetch(e.request).then(r => {
      // Only cache good responses — never cache 404s/errors.
      if (r.ok && new URL(e.request.url).origin === self.location.origin) {
        const copy = r.clone();
        caches.open(CACHE).then(c => c.put(e.request, copy)).catch(() => {});
      }
      return r;
    }).catch(() => caches.match(e.request).then(m => {
      if (m) return m;
      // Offline fallback to the app shell only for page navigations,
      // never for images/API-style requests (those should fail cleanly).
      if (e.request.mode === 'navigate') return caches.match('index.html');
      return Response.error();
    }))
  );
});
