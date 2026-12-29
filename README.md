# Tic Tac Toe

An installable, offline-capable browser game for Android, iOS and desktop.
Plain HTML, CSS and JavaScript: no dependencies and no build step.

## Run

```sh
npm start   # http://localhost:8080
npm test    # game rules and computer player
```

## Deploy

Upload the `public/` folder to any static host. It must be served over HTTPS,
otherwise phones won't enable offline support or full installation.

## Install on a phone

- **Android (Chrome):** tap **Install app** in the game, or use the browser menu.
- **iOS (Safari):** tap **Share**, then **Add to Home Screen**.

## Notes

- Updates are downloaded in the background and appear on the next launch.
- If you add a file the game needs offline, list it in `FILES` in `public/sw.js`
  and bump the cache version there.
- `npm run icons` regenerates the icons from `scripts/make-icons.js`.
# tic-tac-toe node version
