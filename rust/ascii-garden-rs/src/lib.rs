//! ASCII Garden WebAssembly Core Engine
//! Zero-copy linear memory buffers, 2D diffusion, spatial boids, and WebGL2 cell packer.

mod boids;
mod diffusion;
mod grid;

use wasm_bindgen::prelude::*;

pub use boids::*;
pub use diffusion::*;
pub use grid::*;

#[inline(always)]
fn glyph_to_index(code: u16) -> u8 {
    if (32..=126).contains(&code) {
        (code - 32 + 1) as u8
    } else {
        match code {
            0x00B0 => 96,  // °
            0x00A7 => 97,  // §
            0x00B7 => 98,  // ·
            0x2022 => 99,  // •
            0x25CF => 100, // ●
            _ => 0,
        }
    }
}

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

/// Zero-copy persistent grid & WebGL2 texture packer in WASM linear memory.
#[wasm_bindgen]
pub struct GardenGrid {
    cols: usize,
    rows: usize,
    energy: Vec<f32>,
    energy_tmp: Vec<f32>,
    cell_flag: Vec<u8>,
    cell_fill: Vec<u32>,
    cell_color: Vec<u32>,
    cell_glyph: Vec<u16>,
    tex_cells: Vec<u8>,
    tex_fills: Vec<u8>,
}

#[wasm_bindgen]
impl GardenGrid {
    #[wasm_bindgen(constructor)]
    pub fn new(cols: usize, rows: usize) -> GardenGrid {
        let size = cols * rows;
        GardenGrid {
            cols,
            rows,
            energy: vec![0.0; size],
            energy_tmp: vec![0.0; size],
            cell_flag: vec![0; size],
            cell_fill: vec![0; size],
            cell_color: vec![0; size],
            cell_glyph: vec![0; size],
            tex_cells: vec![0; size * 4],
            tex_fills: vec![0; size * 4],
        }
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.cols = cols;
        self.rows = rows;
        let size = cols * rows;
        self.energy.resize(size, 0.0);
        self.energy_tmp.resize(size, 0.0);
        self.cell_flag.resize(size, 0);
        self.cell_fill.resize(size, 0);
        self.cell_color.resize(size, 0);
        self.cell_glyph.resize(size, 0);
        self.tex_cells.resize(size * 4, 0);
        self.tex_fills.resize(size * 4, 0);
    }

    pub fn clear_energy(&mut self) {
        self.energy.fill(0.0);
    }

    pub fn clear_flags(&mut self) {
        self.cell_flag.fill(0);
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
        std::mem::swap(&mut self.energy, &mut self.energy_tmp);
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

    /// Packs cell flags, fill rects, glyph indices, foreground colors, and trail dots
    /// into two RGBA8 textures in WASM linear memory for zero-copy WebGL2 upload.
    pub fn pack_webgl(&mut self, time: f32, trail_alpha: f32) {
        let cols = self.cols;
        let len = cols * self.rows;
        let t5 = time * 5.0;

        for i in 0..len {
            let off = i * 4;
            let flag = self.cell_flag[i];

            if flag != 0 {
                let c = self.cell_color[i];
                let gi = glyph_to_index(self.cell_glyph[i]);
                self.tex_cells[off] = gi;
                self.tex_cells[off + 1] = ((c >> 16) & 255) as u8;
                self.tex_cells[off + 2] = ((c >> 8) & 255) as u8;
                self.tex_cells[off + 3] = (c & 255) as u8;
            } else {
                self.tex_cells[off] = 0;
            }

            if flag == 1 {
                // Solid background cell fill (rt = 1)
                let f = self.cell_fill[i];
                self.tex_fills[off] = ((f >> 16) & 255) as u8;
                self.tex_fills[off + 1] = ((f >> 8) & 255) as u8;
                self.tex_fills[off + 2] = (f & 255) as u8;
                self.tex_fills[off + 3] = 255;
            } else {
                let d = self.energy[i];
                if d >= 0.12 {
                    let u = (i % cols) as i32;
                    let b = (i / cols) as i32;
                    let g = 0.75 + 0.25 * (t5 + (fast_hash3(u, b, 3) as f32) * 40.0).sin();
                    let bucket = ((d * g * 24.0).floor() as i32 - 1).clamp(0, 5);
                    let a = (trail_alpha * ((bucket + 1) as f32 / 6.0) * 255.0)
                        .round()
                        .clamp(1.0, 250.0) as u8;
                    self.tex_fills[off] = a;
                    self.tex_fills[off + 1] = if d > 0.6 { 1 } else { 0 };
                    self.tex_fills[off + 2] = 0;
                    self.tex_fills[off + 3] = 128;
                } else {
                    self.tex_fills[off + 3] = 0;
                }
            }
        }
    }

    pub fn energy_ptr(&self) -> *const f32 {
        self.energy.as_ptr()
    }
    pub fn energy_tmp_ptr(&self) -> *const f32 {
        self.energy_tmp.as_ptr()
    }
    pub fn cell_flag_ptr(&self) -> *const u8 {
        self.cell_flag.as_ptr()
    }
    pub fn cell_fill_ptr(&self) -> *const u32 {
        self.cell_fill.as_ptr()
    }
    pub fn cell_color_ptr(&self) -> *const u32 {
        self.cell_color.as_ptr()
    }
    pub fn cell_glyph_ptr(&self) -> *const u16 {
        self.cell_glyph.as_ptr()
    }
    pub fn tex_cells_ptr(&self) -> *const u8 {
        self.tex_cells.as_ptr()
    }
    pub fn tex_fills_ptr(&self) -> *const u8 {
        self.tex_fills.as_ptr()
    }
}
