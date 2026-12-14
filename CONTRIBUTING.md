# Contributing to ASCII Garden

Thank you for helping make ASCII Garden faster, prettier, and more alive!

## Prerequisites
- Chrome, Edge, Brave, or Arc (`chrome://extensions`)
- [Rust](https://rustup.rs/) with `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- [`wasm-bindgen-cli`](https://rustwasm.github.io/wasm-bindgen/) (`cargo install wasm-bindgen-cli`)

## Local Development

1. **Load the unpacked extension**
   - Open `chrome://extensions`, enable **Developer mode**, click **Load unpacked**, and select the repo root.
2. **Modify & rebuild Rust WASM** (if editing `rust/ascii-garden-rs/src/*.rs`)
   ```bash
   cargo build --manifest-path rust/ascii-garden-rs/Cargo.toml --release --target wasm32-unknown-unknown
   wasm-bindgen --target web --out-dir assets/rust rust/ascii-garden-rs/target/wasm32-unknown-unknown/release/ascii_garden_rs.wasm
   ```
3. **Reload & inspect**
   - Refresh your New Tab (`Ctrl+T` / `Cmd+T`) and verify zero DevTools console errors across affected species and the Tweaks drawer.

## Style & Performance Guidelines
- Keep simulation & ASCII SDF loops allocation-free in Rust (`rust/ascii-garden-rs/src/`).
- Avoid forced synchronous DOM reflows (`offsetWidth`/`scrollHeight`) inside animation frames or per-second timers.
- Respect reduced-motion preferences and ensure background tabs drop to 0% CPU/GPU usage.
