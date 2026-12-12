# Buul

The Buul board game (Ixi'im Beel and Noj Ba'atel), with bots and online play through Firebase, built with the Mati Mati brand and the shared Mati Mati theme (`../theme/`: palette of the day, light and dark).

Written in Rust and compiled to WebAssembly:

| Crate | What it does |
|---|---|
| `crates/core` (`buul-core`) | The rules, the bots, piece colours and nickname rules. No interface; tested with `cargo test`. |
| `crates/app` (`buul-app`) | The whole interface, written with [Leptos](https://leptos.dev) and compiled to WebAssembly. Its text is in `crates/app/i18n/` (English and Spanish). |
| `crates/site` (`buul-site`) | Builds everything into `dist/` and serves it locally. |

Firebase (accounts and online games) has no Rust SDK, so `crates/app/js/bridge.js` is a small JavaScript file that loads Firebase's official web SDK from Google's CDN and passes data to Rust as JSON. Its settings are public by design; `firestore.rules` protects the data.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked   # same version as crates/app/Cargo.toml

cargo test --workspace                 # rules, bots, nicknames, text
cargo run -p buul-site -- --serve      # build into dist/ and serve at http://127.0.0.1:3000/
```

`static/` holds the page, the styles, sounds and images; the build copies it into `dist/` with `../theme/` and the WebAssembly in `dist/pkg/`. All links are relative, so it works under any address (the site serves it at `/matimati/buul/`).

Add `?debug` to the address to see which build loaded and what the device reports, and `?testsession` to keep a sign-in in one tab only (to play yourself online from two tabs). The JavaScript and React version this replaced is in this folder's git history.
