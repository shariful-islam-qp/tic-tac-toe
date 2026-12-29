# Tic Tac Toe

An installable, offline-capable browser game for Android, iOS and desktop.
Written in Rust with [Leptos](https://leptos.dev) and compiled to WebAssembly.

The original JavaScript version is on the `main` branch.

## Set up

Install [Rust](https://rustup.rs), then:

```sh
rustup target add wasm32-unknown-unknown
brew install trunk   # or: cargo install --locked trunk
```

## Run

```sh
trunk serve   # http://localhost:8081, reloads when you save
cargo test    # game rules, computer player and saved settings
```

Offline support is only on in release builds, so that caching doesn't hide your
changes. To try it, use a separate port: `trunk serve --release --port 8082`.

## Deploy

```sh
trunk build --release
```

Upload the `dist/` folder to any static host. It must be served over HTTPS,
otherwise phones won't enable offline support or full installation.

## Install on a phone

- **Android (Chrome):** tap **Install app** in the game, or use the browser menu.
- **iOS (Safari):** tap **Share**, then **Add to Home Screen**.

## Code

| File | Purpose |
| --- | --- |
| `src/game.rs` | Rules and computer player |
| `src/settings.rs` | Saved settings and scores |
| `src/browser.rs` | Vibration, installation and offline support |
| `src/main.rs` | User interface |
| `public/sw.js` | Service worker, which has to be JavaScript |

## Notes

- Updates download in the background and appear once the game has been closed
  and reopened.
- If you add a file the game needs offline, list it in `FILES` in `public/sw.js`.
- `node scripts/make-icons.mjs` regenerates the icons.
