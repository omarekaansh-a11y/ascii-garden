//! ASCII Garden WebAssembly Core Engine
//! Zero-copy linear memory buffers, 2D SIMD diffusion, spatial boids, rasterizer, and unified simulation.

pub mod boids;
pub mod diffusion;
pub mod fast_math;
pub mod grid;
pub mod raster;
pub mod sim;
pub mod sim_types;
#[cfg(feature = "full_species")]
pub mod species_flyers;
#[cfg(feature = "full_species")]
pub mod species_swimmers;
pub mod tweaks;

use wasm_bindgen::prelude::*;

pub use boids::*;
pub use diffusion::*;
pub use fast_math::*;
pub use grid::*;
pub use raster::*;
pub use sim::*;
pub use sim_types::*;
pub use tweaks::*;

#[wasm_bindgen]
pub fn rust_diffuse_energy(
    energy: &mut [f32],
    energy_tmp: &mut [f32],
    cols: usize,
    rows: usize,
    dt: f32,
    trail_fade: f32,
) {
    diffuse_energy(energy, energy_tmp, cols, rows, dt, trail_fade);
    energy.copy_from_slice(energy_tmp);
}

#[wasm_bindgen]
pub fn rust_stamp_energy(
    energy: &mut [f32],
    cols: usize,
    rows: usize,
    cx: f32,
    cy: f32,
    radius: i32,
    amount: f32,
    cw: f32,
    ch: f32,
) {
    stamp_energy(energy, cols, rows, cx, cy, radius, amount, cw, ch);
}

#[wasm_bindgen]
pub fn rust_shed_energy(
    energy: &mut [f32],
    cols: usize,
    rows: usize,
    x: f32,
    y: f32,
    amount: f32,
    cw: f32,
    ch: f32,
    trail: f32,
) {
    shed_energy(energy, cols, rows, x, y, amount, cw, ch, trail);
}

#[wasm_bindgen]
pub fn rust_flock_separate(
    xs: &[f32],
    ys: &[f32],
    depths: &[f32],
    spans: &[f32],
    acc_xs: &mut [f32],
    acc_ys: &mut [f32],
    separation: f32,
    i_factor: f32,
) {
    compute_flock_separation(xs, ys, depths, spans, acc_xs, acc_ys, separation, i_factor);
}

#[wasm_bindgen]
pub fn rust_clear_flags(flags: &mut [u8]) {
    clear_flags(flags);
}
