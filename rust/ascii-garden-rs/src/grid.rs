//! Grid memory buffers, color utilities, and fast WebGL2 cell packing.

use wasm_bindgen::prelude::*;

use crate::diffusion::{diffuse_energy, shed_energy, stamp_energy};
use crate::fast_math::{fast_hash3_f32, fast_sin};

const GLYPH_ASCII_LUT: [u8; 128] = {
    let mut t = [0u8; 128];
    let mut i = 32usize;
    while i <= 126 {
        t[i] = (i - 32 + 1) as u8;
        i += 1;
    }
    t
};

#[inline(always)]
pub fn glyph_to_index(code: u16) -> u8 {
    if code < 128 {
        GLYPH_ASCII_LUT[code as usize]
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

#[inline(always)]
pub fn fast_hash3_f64(t: i32, e: i32, s: i32) -> f64 {
    let mut i = t
        .wrapping_mul(374761393)
        ^ e.wrapping_mul(668265263)
        ^ s.wrapping_mul(1442695041);
    i = (i ^ (i as u32 >> 13) as i32).wrapping_mul(1274126177);
    i ^= (i as u32 >> 16) as i32;
    (i as u32) as f64 / 4294967296.0
}

#[inline(always)]
pub fn clamp_f32(val: f32, min: f32, max: f32) -> f32 {
    if val < min {
        min
    } else if val > max {
        max
    } else {
        val
    }
}

#[inline(always)]
pub fn pack_rgb(r: f32, g: f32, b: f32) -> u32 {
    let ir = clamp_f32(r.round(), 0.0, 255.0) as u32;
    let ig = clamp_f32(g.round(), 0.0, 255.0) as u32;
    let ib = clamp_f32(b.round(), 0.0, 255.0) as u32;
    (ir << 16) | (ig << 8) | ib
}

#[inline(always)]
pub fn fade_rgb(r: f32, g: f32, b: f32, bg_r: f32, bg_g: f32, bg_b: f32, fog: f32) -> u32 {
    let fr = r + (bg_r - r) * fog;
    let fg = g + (bg_g - g) * fog;
    let fb = b + (bg_b - b) * fog;
    pack_rgb(fr, fg, fb)
}

#[inline(always)]
pub fn clear_flags(flags: &mut [u8]) {
    flags.fill(0);
}

fn build_trail_phase(cols: usize, rows: usize) -> Vec<f32> {
    let mut phase = Vec::with_capacity(cols * rows);
    for b in 0..rows as i32 {
        for u in 0..cols as i32 {
            phase.push(fast_hash3_f32(u, b, 3) * 40.0);
        }
    }
    phase
}

/// Zero-copy persistent grid & WebGL2 texture packer in WASM linear memory.
#[wasm_bindgen]
pub struct GardenGrid {
    pub(crate) cols: usize,
    pub(crate) rows: usize,
    pub(crate) cw: f32,
    pub(crate) ch: f32,
    pub(crate) bg_r: f32,
    pub(crate) bg_g: f32,
    pub(crate) bg_b: f32,
    pub(crate) theme_dark: bool,
    pub(crate) energy: Vec<f32>,
    pub(crate) energy_tmp: Vec<f32>,
    pub(crate) cell_flag: Vec<u8>,
    pub(crate) cell_fill: Vec<u32>,
    pub(crate) cell_color: Vec<u32>,
    pub(crate) cell_glyph: Vec<u16>,
    pub(crate) tex_cells: Vec<u8>,
    pub(crate) tex_fills: Vec<u8>,
    pub(crate) trail_phase: Vec<f32>,
}

#[wasm_bindgen]
impl GardenGrid {
    #[wasm_bindgen(constructor)]
    pub fn new(cols: usize, rows: usize) -> GardenGrid {
        let size = cols * rows;
        GardenGrid {
            cols,
            rows,
            cw: 12.0,
            ch: 18.0,
            bg_r: 6.0,
            bg_g: 7.0,
            bg_b: 12.0,
            theme_dark: true,
            energy: vec![0.0; size],
            energy_tmp: vec![0.0; size],
            cell_flag: vec![0; size],
            cell_fill: vec![0; size],
            cell_color: vec![0; size],
            cell_glyph: vec![0; size],
            tex_cells: vec![0; size * 4],
            tex_fills: vec![0; size * 4],
            trail_phase: build_trail_phase(cols, rows),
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
        self.trail_phase = build_trail_phase(cols, rows);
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
        let len = self.cols * self.rows;
        if len == 0 {
            return;
        }
        let t5 = time * 5.0;

        // Precompute the 6 discrete trail alpha buckets once per frame (zero divisions in loop).
        let mut alpha_lut = [0u8; 6];
        for b in 0..6 {
            alpha_lut[b] = (trail_alpha * ((b + 1) as f32 / 6.0) * 255.0)
                .round()
                .clamp(1.0, 250.0) as u8;
        }

        let cell_flag = &self.cell_flag[..len];
        let cell_fill = &self.cell_fill[..len];
        let cell_color = &self.cell_color[..len];
        let cell_glyph = &self.cell_glyph[..len];
        let energy = &self.energy[..len];
        let trail_phase = &self.trail_phase[..len];
        let tex_cells = &mut self.tex_cells[..len * 4];
        let tex_fills = &mut self.tex_fills[..len * 4];

        for i in 0..len {
            let off = i * 4;
            let flag = cell_flag[i];

            if flag == 0 {
                tex_cells[off] = 0;
                let d = energy[i];
                if d < 0.12 {
                    tex_fills[off + 3] = 0;
                } else {
                    let g = 0.75 + 0.25 * fast_sin(t5 + trail_phase[i]);
                    let bucket = ((d * g * 24.0).floor() as i32 - 1).clamp(0, 5) as usize;
                    tex_fills[off] = alpha_lut[bucket];
                    tex_fills[off + 1] = if d > 0.6 { 1 } else { 0 };
                    tex_fills[off + 2] = 0;
                    tex_fills[off + 3] = 128;
                }
                continue;
            }

            let c = cell_color[i];
            let gi = glyph_to_index(cell_glyph[i]);
            tex_cells[off] = gi;
            tex_cells[off + 1] = ((c >> 16) & 255) as u8;
            tex_cells[off + 2] = ((c >> 8) & 255) as u8;
            tex_cells[off + 3] = (c & 255) as u8;

            if flag == 1 {
                // Solid background cell fill (rt = 1)
                let f = cell_fill[i];
                tex_fills[off] = ((f >> 16) & 255) as u8;
                tex_fills[off + 1] = ((f >> 8) & 255) as u8;
                tex_fills[off + 2] = (f & 255) as u8;
                tex_fills[off + 3] = 255;
            } else {
                let d = energy[i];
                if d < 0.12 {
                    tex_fills[off + 3] = 0;
                } else {
                    let g = 0.75 + 0.25 * fast_sin(t5 + trail_phase[i]);
                    let bucket = ((d * g * 24.0).floor() as i32 - 1).clamp(0, 5) as usize;
                    tex_fills[off] = alpha_lut[bucket];
                    tex_fills[off + 1] = if d > 0.6 { 1 } else { 0 };
                    tex_fills[off + 2] = 0;
                    tex_fills[off + 3] = 128;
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
