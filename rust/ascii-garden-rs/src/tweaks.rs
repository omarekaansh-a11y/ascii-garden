//! High-performance Tweaks UI state, normalization, dirty-tracking, and palette math.

use wasm_bindgen::prelude::*;

/// Computes a 3x3 luminance-preserving RGB hue-rotation matrix into `out` (length >= 9).
#[wasm_bindgen]
pub fn rust_compute_hue_matrix(deg: f32, out: &mut [f32]) {
    if out.len() < 9 {
        return;
    }
    let rad = deg * (std::f32::consts::PI / 180.0);
    let c = rad.cos();
    let s = rad.sin();
    out[0] = 0.213 + c * 0.787 - s * 0.213;
    out[1] = 0.715 - c * 0.715 - s * 0.715;
    out[2] = 0.072 - c * 0.072 + s * 0.928;
    out[3] = 0.213 - c * 0.213 + s * 0.143;
    out[4] = 0.715 + c * 0.285 + s * 0.140;
    out[5] = 0.072 - c * 0.072 - s * 0.283;
    out[6] = 0.213 - c * 0.213 - s * 0.787;
    out[7] = 0.715 - c * 0.715 + s * 0.715;
    out[8] = 0.072 + c * 0.928 + s * 0.072;
}

/// Zero-copy batch state, fill-percentage, and dirty-bitmask evaluator for the Tweaks panel.
#[wasm_bindgen]
pub struct TweaksPanel {
    mins: Vec<f32>,
    maxs: Vec<f32>,
    inv_spans: Vec<f32>,
    defs: Vec<f32>,
    values: Vec<f32>,
    fill_pcts: Vec<f32>,
    disabled_mask: u32,
}

#[wasm_bindgen]
impl TweaksPanel {
    #[wasm_bindgen(constructor)]
    pub fn new() -> TweaksPanel {
        TweaksPanel {
            mins: Vec::with_capacity(32),
            maxs: Vec::with_capacity(32),
            inv_spans: Vec::with_capacity(32),
            defs: Vec::with_capacity(32),
            values: Vec::with_capacity(32),
            fill_pcts: Vec::with_capacity(32),
            disabled_mask: 0,
        }
    }

    pub fn register_knob(&mut self, min: f32, max: f32, def_val: f32, init_val: f32) -> usize {
        let idx = self.mins.len();
        let span = max - min;
        let inv = if span > 1e-9 { 100.0 / span } else { 0.0 };
        let clamped = init_val.clamp(min, max);
        let pct = ((clamped - min) * inv).clamp(0.0, 100.0);
        self.mins.push(min);
        self.maxs.push(max);
        self.inv_spans.push(inv);
        self.defs.push(def_val);
        self.values.push(clamped);
        self.fill_pcts.push(pct);
        idx
    }

    pub fn set_knob(&mut self, idx: usize, val: f32) -> f32 {
        if idx >= self.mins.len() {
            return 0.0;
        }
        let clamped = val.clamp(self.mins[idx], self.maxs[idx]);
        let pct = ((clamped - self.mins[idx]) * self.inv_spans[idx]).clamp(0.0, 100.0);
        self.values[idx] = clamped;
        self.fill_pcts[idx] = pct;
        pct
    }

    /// Synchronizes all knob values + disabled bits in a single pass and returns a 32-bit dirty mask.
    pub fn sync_knobs(&mut self, values_in: &[f32], disabled_mask: u32) -> u32 {
        let count = self.mins.len().min(values_in.len()).min(32);
        let dis_changed = self.disabled_mask ^ disabled_mask;
        self.disabled_mask = disabled_mask;
        let mut dirty: u32 = dis_changed;

        for i in 0..count {
            let v = values_in[i].clamp(self.mins[i], self.maxs[i]);
            if (v - self.values[i]).abs() > 1e-6 {
                self.values[i] = v;
                self.fill_pcts[i] = ((v - self.mins[i]) * self.inv_spans[i]).clamp(0.0, 100.0);
                dirty |= 1u32 << i;
            }
        }
        dirty
    }

    /// Resets all registered knobs to their defaults and returns the dirty bitmask.
    pub fn reset_all(&mut self) -> u32 {
        let count = self.mins.len().min(32);
        let mut dirty: u32 = 0;
        for i in 0..count {
            let d = self.defs[i].clamp(self.mins[i], self.maxs[i]);
            if (d - self.values[i]).abs() > 1e-6 {
                self.values[i] = d;
                self.fill_pcts[i] = ((d - self.mins[i]) * self.inv_spans[i]).clamp(0.0, 100.0);
                dirty |= 1u32 << i;
            }
        }
        dirty
    }

    /// Computes a 32-bit visibility bitmask for rows intersecting `[scroll_top - pad, scroll_top + view_h + pad]`.
    pub fn compute_visible_mask(
        &self,
        scroll_top: f32,
        view_h: f32,
        pad: f32,
        row_tops: &[f32],
        row_heights: &[f32],
    ) -> u32 {
        let n = row_tops.len().min(row_heights.len()).min(32);
        let min_y = scroll_top - pad;
        let max_y = scroll_top + view_h + pad;
        let mut mask: u32 = 0;
        for i in 0..n {
            let top = row_tops[i];
            let bot = top + row_heights[i];
            if bot >= min_y && top <= max_y {
                mask |= 1u32 << i;
            }
        }
        mask
    }

    /// Computes clamped tooltip (x, y) coordinates packed as `(x & 0xffff) | ((y & 0xffff) << 16)`.
    pub fn compute_tooltip_pos(
        &self,
        row_top: f32,
        row_height: f32,
        drawer_left: f32,
        tip_w: f32,
        tip_h: f32,
        win_h: f32,
    ) -> u32 {
        let x = (drawer_left - 10.0 - tip_w).max(8.0).round() as u32;
        let max_y = (win_h - tip_h - 8.0).max(8.0);
        let y = (row_top + row_height * 0.5 - tip_h * 0.5)
            .clamp(8.0, max_y)
            .round() as u32;
        (x & 0xFFFF) | ((y & 0xFFFF) << 16)
    }

    pub fn fill_pcts_ptr(&self) -> *const f32 {
        self.fill_pcts.as_ptr()
    }

    pub fn values_ptr(&self) -> *const f32 {
        self.values.as_ptr()
    }
}
