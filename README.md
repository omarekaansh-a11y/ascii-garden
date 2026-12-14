<div align="center">

<img src="icons/icon128.png" alt="ASCII Garden" width="96" height="96" />

# ASCII Garden

**A calm, interactive ASCII wildlife ecosystem for your Chrome New Tab — powered by Rust WebAssembly (SIMD128) & WebGL2.**

[![Version](https://img.shields.io/badge/version-1.0.1%20MV3-0f172a?style=flat-square&logo=googlechrome&logoColor=white)](manifest.json)
[![Engine](https://img.shields.io/badge/engine-Rust%20WASM%20%2B%20WebGL2-dea584?style=flat-square&logo=rust&logoColor=white)](rust/ascii-garden-rs/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-22c55e?style=flat-square)](LICENSE)
[![Zero Dependencies](https://img.shields.io/badge/runtime%20deps-0-3b82f6?style=flat-square)](#architecture)
[![Releases](https://img.shields.io/github/v/release/omarekaansh-a11y/ascii-garden?style=flat-square&color=f59e0b)](https://github.com/omarekaansh-a11y/ascii-garden/releases)

[Install Extension](#-install-as-a-chrome-extension) · [9 Species](#-the-9-species) · [Performance](#-performance--architecture) · [Keyboard](#-keyboard-shortcuts) · [Build from Source](#-build-from-source)

<br />

<img width="1366" height="768" alt="ASCII Garden New Tab Preview" src="https://github.com/user-attachments/assets/d56057ef-4c63-4d14-ac6b-be9ae85f6580" />

</div>

---

## ✨ Highlights

- **9 Living ASCII Ecosystems** — Pick any creature from the draggable top pill bar (keys `1`–`9`); your choice persists across visits.
- **Rust WASM + SIMD128 + WebGL2 Pipeline** — Zero-allocation Structure-of-Arrays (SoA) simulation, spatial hash boids, SIMD128 trail diffusion, and GPU glyph-atlas instancing (`0.65–4.66 ms/frame` standard density, 144 Hz ready).
- **Liquid-Glass Search Composer** — Redirects cleanly to your browser's default search engine or opens URLs directly, with **Add tabs or files**, voice input, and instant search suggestions.
- **Odometer Clock & Dynamic Greeting** — Crisp tabular numerals that roll smoothly like a mechanical odometer wheel (click or use Tweaks to switch `12h` / `24h`), paired with a time-of-day greeting (double-click the name to customize).
- **Frosted-Glass Bookmarks Bar** — Displays your browser's bookmarks and nested folders with live favicons and smart overflow handling.
- **Granular Tweaks Drawer** — Customize Max FPS (`30–144`), 12h/24h clock, per-species behavior & physics, universal Looks (`Hue Shift`, `Shimmer`, `Sparkle`, `Fog`, `Trails`, `Grid`, `Detail`), and Liquid-Glass composer geometry. Double-click any label to reset.
- **Zero Battery Drain in Background** — Rendering automatically suspends when you switch tabs, dropping CPU & GPU usage to **0%**.
- **100% Local & Private** — Zero telemetry, zero tracking, zero external analytics ([Privacy Policy](PRIVACY.md)).

---

## 🦋 The 9 Species

| # | Animal | How it moves & reacts |
|---|---|---|
| `1` | **Butterfly** | Blue morphos on migration: flutter, zigzag, and glide with wings flat |
| `2` | **Koi** | Lazy S-curves on bendy spines across *kohaku*, *sanke*, *showa*, *ogon*, and *chagoi* varieties; **tap** to drop food and nearby koi swim over to eat |
| `3` | **Jellyfish** | Bioluminescent magenta: each pulse lights the bell up, then the glow eases out; frilly twisting arms and ambient marine snow (made for dark mode) |
| `4` | **Dragonfly** | Emerald hawkers: hover, dart, and cruise; white eyes with black pupils on nearer ones, striped green thorax, emerald-banded body, and clear veined wings with a sweeping glint |
| `5` | **Frog** | Spotted leopard frogs that sit, breathe, and blink, then leap in an arc (scaling larger at the apex) with a water splash on landing |
| `6` | **Crane** | Red-crowned cranes inspired by ink paintings: individual flapping paces and occasional glides, broad white wings with splayed primaries and black secondaries, red crown, dark eyes |
| `7` | **Crab** | Scuttle sideways in bursts with stepping legs and footprints in the sand; **tap** to startle them sideways with claws raised |
| `8` | **Sea Turtle** | Green sea turtles with rhythmic front-flipper paddle strokes and long graceful glides; amber-gold and olive mosaic carapace with distinct scute tiles |
| `9` | **Firefly** | Bioluminescent night swarm: dark bronze/olive chitin, fluttering micro-wings, warm golden-yellow and chartreuse lanterns; move your cursor nearby and they flock toward your light |

Everywhere in the garden:
- Smaller creatures sit farther back in depth, move slower, and blend smoothly into atmospheric fog.
- Creatures exiting downstream wrap seamlessly back upstream.
- **Click anywhere** to scatter or interact with nearby wildlife (ripples, food pellets, splashes, or startled bursts).

---

## ⚡ Performance & Architecture

| Layer | Implementation |
|---|---|
| **Simulation & Flock (`GardenSim`)** | Rust → WebAssembly (`+simd128`, LTO, `opt-level=3`): persistent SoA creature pools, reusable scratch spatial hash grid (`boids.rs`), and zero-`libm` polynomial/LUT math (`fast_math.rs`) |
| **ASCII Rasterizer & Diffusion (`GardenGrid`)** | SIMD128 Laplacian heat diffusion (`diffusion.rs`), tight rotated-OBB cellular probe culling (`raster.rs`), zero-copy linear memory texture packing (`grid.rs`) |
| **GPU Renderer** | WebGL2 full-screen triangle shader + dynamic R8 glyph atlas (`100` glyphs) + dual `RGBA8` cell/fill texture uploads |
| **Tweaks UI (`TweaksPanel`)** | Rust WASM batch knob normalization, 32-bit dirty bitmasks, visible-row stagger culling, and cached DOM/CSS compositor hints |

- **Codebase composition**: **57.2% Rust** (73.6% raw LOC) handling **100%** of per-frame simulation, diffusion, packing, and rasterization.
- **Frame times** (1920×1080 WebGL2, standard density): **0.65–4.66 ms/frame** across all 9 species — well inside 60 Hz (`16.67 ms`) and 144 Hz (`6.94 ms`) budgets, with **~8.8% CPU** at 144 FPS target.

---

## 📦 Install as a Chrome Extension

1. Download **`ascii-garden-extension.zip`** from the [**Latest Release**](https://github.com/omarekaansh-a11y/ascii-garden/releases/latest) and unzip it (or clone this repository).
2. Open `chrome://extensions` in Chrome (or `edge://extensions`, `brave://extensions`, `arc://extensions`).
3. Toggle **Developer mode** ON in the top-right corner.
4. Click **Load unpacked** and select the extracted `ascii-garden` folder (containing `manifest.json`).
5. Open a new tab (`Ctrl + T` / `Cmd + T`)!

---

## ⌨️ Keyboard Shortcuts

| Key | Action |
|---|---|
| `1` – `9` | Switch animal (*Butterfly, Koi, Jellyfish, Dragonfly, Frog, Crane, Crab, Sea Turtle, Firefly*) |
| `Esc` | Close the Tweaks drawer or Bookmarks folder menu |

---

## 🛠 Build from Source

Requires Rust with `wasm32-unknown-unknown` and `wasm-bindgen-cli`:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli

cargo build --manifest-path rust/ascii-garden-rs/Cargo.toml --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir assets/rust rust/ascii-garden-rs/target/wasm32-unknown-unknown/release/ascii_garden_rs.wasm
```

---

## 🙏 Credits & License

Built on the engine and renderer from [ascii-animals](https://github.com/DesignerStephen1/ascii-animals) by Stephen and [ascii-sharks](https://github.com/stackedlol/ascii-sharks).  
Released under the [MIT License](LICENSE).
