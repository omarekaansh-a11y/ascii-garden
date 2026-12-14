## Summary
<!-- Briefly describe what changed and why. -->

## Type of Change
- [ ] New species / visual effect
- [ ] Rust WASM / WebGL2 performance improvement
- [ ] Extension UI / CSS / New Tab feature
- [ ] Documentation / build / chore

## Verification
- [ ] `cargo build --manifest-path rust/ascii-garden-rs/Cargo.toml --release --target wasm32-unknown-unknown` passes
- [ ] JS syntax checks pass (`node --check assets/*.js`)
- [ ] Loaded unpacked in `chrome://extensions` with 0 console errors
