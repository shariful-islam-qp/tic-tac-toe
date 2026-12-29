// Serves the game from cache so it opens instantly and works offline.
//
// Trunk replaces __BUILD__ with a checksum of the build (see Trunk.toml). A new
// build is downloaded in full to its own cache, and takes over once the game has
// been closed, so files from different builds are never mixed.

const PREFIX = 'tictactoe-';
const CACHE = `${PREFIX}__BUILD__`;
const FILES = [
  './',
  'styles.css',
  'tictactoe.js',
  'tictactoe_bg.wasm',
  'manifest.webmanifest',
  'icons/icon-192.png',
  'icons/icon-512.png',
  'icons/apple-touch-icon.png',
];

self.addEventListener('install', (event) => {
  // Skip the HTTP cache, which may still hold files from an older build.
  const requests = FILES.map((file) => new Request(file, { cache: 'reload' }));
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(requests)));
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((key) => key.startsWith(PREFIX) && key !== CACHE)
            .map((key) => caches.delete(key)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (
    request.method !== 'GET' ||
    new URL(request.url).origin !== self.location.origin
  ) {
    return;
  }

  // Every page load is the same single page, whatever the query string.
  const key = request.mode === 'navigate' ? './' : request;
  event.respondWith(
    caches
      .open(CACHE)
      .then((cache) => cache.match(key))
      .then((cached) => cached ?? fetch(request)),
  );
});
