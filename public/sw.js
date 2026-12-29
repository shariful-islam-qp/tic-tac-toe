// Serves the game from cache so it opens instantly and works offline, while
// refreshing the cache in the background. Updates appear on the next launch.

const PREFIX = 'tictactoe-';
const CACHE = `${PREFIX}v1`;
const FILES = [
  './',
  'styles.css',
  'app.js',
  'game.js',
  'manifest.webmanifest',
  'icons/icon-192.png',
  'icons/icon-512.png',
  'icons/apple-touch-icon.png',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(FILES))
      .then(() => self.skipWaiting()),
  );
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

  const refresh = fetch(request.url, { cache: 'no-cache' }).then(
    async (response) => {
      if (response.ok) {
        const cache = await caches.open(CACHE);
        await cache.put(key, response.clone());
      }
      return response;
    },
  );

  event.waitUntil(refresh.catch(() => {})); // being offline is expected
  event.respondWith(caches.match(key).then((cached) => cached ?? refresh));
});
