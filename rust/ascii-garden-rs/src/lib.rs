//! ASCII Garden WebAssembly Core Engine
//! Accelerated 2D diffusion, boid separation, and cell rendering pipeline.

mod boids;
mod diffusion;
mod grid;

use wasm_bindgen::prelude::*;

pub use boids::*;
pub use diffusion::*;
pub use grid::*;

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
pub fn rust_integrate_motion_batch(
    xs: &mut [f32],
    ys: &mut [f32],
    vxs: &mut [f32],
    vys: &mut [f32],
    acc_xs: &[f32],
    acc_ys: &[f32],
    dt: f32,
    max_speeds: &[f32],
    speeds_out: &mut [f32],
) {
    let n = xs.len();
    for i in 0..n {
        speeds_out[i] = integrate_motion(
            &mut xs[i],
            &mut ys[i],
            &mut vxs[i],
            &mut vys[i],
            acc_xs[i],
            acc_ys[i],
            dt,
            max_speeds[i],
        );
    }
}

#[wasm_bindgen]
pub fn rust_clear_flags(flags: &mut [u8]) {
    clear_flags(flags);
}

#[wasm_bindgen]
pub struct GardenEngine {
    cols: usize,
    rows: usize,
    energy: Vec<f32>,
    energy_tmp: Vec<f32>,
    cell_flag: Vec<u8>,
}

#[wasm_bindgen]
impl GardenEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(cols: usize, rows: usize) -> GardenEngine {
        let size = cols * rows;
        GardenEngine {
            cols,
            rows,
            energy: vec![0.0; size],
            energy_tmp: vec![0.0; size],
            cell_flag: vec![0; size],
        }
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.cols = cols;
        self.rows = rows;
        let size = cols * rows;
        self.energy.resize(size, 0.0);
        self.energy_tmp.resize(size, 0.0);
        self.cell_flag.resize(size, 0);
    }

    pub fn diffuse(&mut self, dt: f32, trail_fade: f32) {
        diffuse_energy(
            &self.energy,
            &mut self.energy_tmp,
            self.cols,
            self.rows,
            dt,
            trail_fade,
        );
        self.energy.copy_from_slice(&self.energy_tmp);
    }

    pub fn stamp(&mut self, cx: f32, cy: f32, radius: i32, amount: f32, cw: f32, ch: f32) {
        stamp_energy(
            &mut self.energy,
            self.cols,
            self.rows,
            cx,
            cy,
            radius,
            amount,
            cw,
            ch,
        );
    }

    pub fn shed(&mut self, x: f32, y: f32, amount: f32, cw: f32, ch: f32, trail: f32) {
        shed_energy(
            &mut self.energy,
            self.cols,
            self.rows,
            x,
            y,
            amount,
            cw,
            ch,
            trail,
        );
    }

    pub fn clear_flags(&mut self) {
        clear_flags(&mut self.cell_flag);
    }
}
