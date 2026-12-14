//! Zero-allocation ASCII rasterizer (`shape`, `line`, `lineBody`, `dot`, `spot`, `shed`)
//! operating directly on `GardenGrid` linear memory buffers.

use std::f32::consts::PI;

use crate::fast_math::{
    fast_atan2, fast_cos, fast_fade_rgb, fast_hash3_f32, fast_hash3_u32, fast_pack_rgb, fast_sin,
};
pub use crate::grid::GardenGrid;
use crate::sim_types::{
    FlockState, InkSample, INK_DARK, INK_DEEP, INK_GLOW, INK_PLAIN, INK_RIM, INK_SHELL,
    INK_SHIMMER, INK_TINT,
};

pub const CELL_EMPTY: u8 = 0;
pub const CELL_FILL: u8 = 1;
pub const CELL_CHAR: u8 = 2;

const GLYPH_IE: &[u16] = &[46, 58, 59, 43, 61, 42, 37, 35]; // ".:;+=*%#"
const GLYPH_CS: &[u16] = &[35, 37, 64]; // "#%@"
const GLYPH_DS: &[u16] = &[111, 42]; // "o*"
const GLYPH_DARK: &[u16] = &[56, 35, 64]; // "8#@"
const GLYPH_NS: &[u16] = &[46, 58, 43, 42]; // ".:+*"
const GLYPH_BS: &[u16] = &[58, 59]; // ":;"
const GLYPH_WS: &[u16] = &[46, 39, 44, 96]; // ".',`"
const GLYPH_GLOW: &[u16] = &[46, 58, 42]; // ".:*"

const SPARKLE_PALETTE: [u32; 3] = [0xFF_FF_FF, 0xE4_F6_FF, 0xC8_F4_FF];

#[inline(always)]
fn apply_hue(r: f32, g: f32, b: f32, hue_on: bool, hue: &[f32; 9]) -> (f32, f32, f32) {
    if !hue_on {
        return (r, g, b);
    }
    (
        hue[0] * r + hue[1] * g + hue[2] * b,
        hue[3] * r + hue[4] * g + hue[5] * b,
        hue[6] * r + hue[7] * g + hue[8] * b,
    )
}

#[inline(always)]
fn angle_glyph(angle: f32) -> u16 {
    let mut e = angle % PI;
    if e < 0.0 {
        e += PI;
    }
    if e < PI * 0.125 || e >= PI * 0.875 {
        b'-' as u16
    } else if e < PI * 0.375 {
        b'\\' as u16
    } else if e < PI * 0.625 {
        b'|' as u16
    } else {
        b'/' as u16
    }
}

impl GardenGrid {
    #[inline(always)]
    pub fn contrast_rgb(theme_dark: bool) -> [f32; 3] {
        if theme_dark {
            [150.0, 160.0, 200.0]
        } else {
            [42.0, 42.0, 59.0]
        }
    }

    #[inline(always)]
    pub fn bg_rgb(theme_dark: bool) -> [f32; 3] {
        if theme_dark {
            [6.0, 7.0, 12.0]
        } else {
            [246.0, 243.0, 236.0]
        }
    }

    #[inline(always)]
    pub fn fog_for(depth: f32, fog_tuning: f32) -> f32 {
        (1.0 - depth) * fog_tuning
    }

    #[inline(always)]
    pub fn cw_f32(&self) -> f32 {
        self.cw
    }

    #[inline(always)]
    pub fn ch_f32(&self) -> f32 {
        self.ch
    }

    #[inline(always)]
    pub fn cols_usize(&self) -> usize {
        self.cols
    }

    #[inline(always)]
    pub fn rows_usize(&self) -> usize {
        self.rows
    }

    #[inline(always)]
    pub fn set_cell_metrics(&mut self, cw: f32, ch: f32) {
        if cw > 0.0 {
            self.cw = cw;
        }
        if ch > 0.0 {
            self.ch = ch;
        }
    }

    #[inline(always)]
    pub fn set_theme_dark(&mut self, dark: bool) {
        self.theme_dark = dark;
        let bg = Self::bg_rgb(dark);
        self.bg_r = bg[0];
        self.bg_g = bg[1];
        self.bg_b = bg[2];
    }

    #[inline(always)]
    pub fn fade_rgb_u32(&self, r: f32, g: f32, b: f32, fog: f32) -> u32 {
        fast_fade_rgb(r, g, b, self.bg_r, self.bg_g, self.bg_b, fog)
    }

    #[inline(always)]
    pub fn cell_index(&self, x: f32, y: f32) -> Option<usize> {
        let col = (x / self.cw).floor() as i32;
        let row = (y / self.ch).floor() as i32;
        if col < 0 || row < 0 || col >= self.cols as i32 || row >= self.rows as i32 {
            None
        } else {
            Some((row as usize) * self.cols + (col as usize))
        }
    }

    #[inline(always)]
    pub fn shed_at(&mut self, x: f32, y: f32, amount: f32, cw: f32, ch: f32, trail: f32) {
        self.shed(x, y, amount, cw, ch, trail);
    }

    #[inline]
    pub fn draw_dot(
        &mut self,
        x: f32,
        y: f32,
        ch: u16,
        rgb: [f32; 3],
        fog: f32,
        hue_on: bool,
        hue: &[f32; 9],
    ) {
        if self.cols == 0 || self.rows == 0 || self.cw <= 0.0 || self.ch <= 0.0 {
            return;
        }
        let Some(idx) = self.cell_index(x, y) else {
            return;
        };
        if self.cell_flag[idx] == CELL_FILL {
            return;
        }
        let (r, g, b) = apply_hue(rgb[0], rgb[1], rgb[2], hue_on, hue);
        self.cell_flag[idx] = CELL_CHAR;
        self.cell_color[idx] = self.fade_rgb_u32(r, g, b, fog);
        self.cell_glyph[idx] = ch;
    }

    #[inline]
    pub fn draw_spot(
        &mut self,
        x: f32,
        y: f32,
        ch: u16,
        fg: [f32; 3],
        bg_fill: [f32; 3],
        fog: f32,
        hue_on: bool,
        hue: &[f32; 9],
    ) {
        if self.cols == 0 || self.rows == 0 || self.cw <= 0.0 || self.ch <= 0.0 {
            return;
        }
        let Some(idx) = self.cell_index(x, y) else {
            return;
        };
        let (fr, fg_c, fb) = apply_hue(fg[0], fg[1], fg[2], hue_on, hue);
        let (br, bg_c, bb) = apply_hue(bg_fill[0], bg_fill[1], bg_fill[2], hue_on, hue);
        self.cell_flag[idx] = CELL_FILL;
        self.cell_fill[idx] = self.fade_rgb_u32(br, bg_c, bb, fog);
        self.cell_color[idx] = self.fade_rgb_u32(fr, fg_c, fb, fog);
        self.cell_glyph[idx] = ch;
    }

    #[inline]
    pub fn draw_line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        rgb: [f32; 3],
        fog: f32,
        glyph_override: u16,
        hue_on: bool,
        hue: &[f32; 9],
    ) {
        if self.cols == 0 || self.rows == 0 || self.cw <= 0.0 || self.ch <= 0.0 {
            return;
        }
        let (r, g, b) = apply_hue(rgb[0], rgb[1], rgb[2], hue_on, hue);
        let packed = self.fade_rgb_u32(r, g, b, fog);
        let dx = x1 - x0;
        let dy = y1 - y0;
        let auto_ch = angle_glyph(fast_atan2(dy, dx));
        let steps = ((dx * dx + dy * dy).sqrt() / (self.cw * 0.5))
            .ceil()
            .max(1.0) as i32;
        let inv_steps = 1.0 / steps as f32;
        let mut last_idx: Option<usize> = None;

        for f in 1..=steps {
            let t = f as f32 * inv_steps;
            if let Some(m) = self.cell_index(x0 + dx * t, y0 + dy * t) {
                if self.cell_flag[m] != CELL_FILL {
                    self.cell_flag[m] = CELL_CHAR;
                    self.cell_color[m] = packed;
                    self.cell_glyph[m] = auto_ch;
                    last_idx = Some(m);
                }
            }
        }
        if glyph_override != 0 {
            if let Some(idx) = last_idx {
                self.cell_glyph[idx] = glyph_override;
            }
        }
    }

    #[inline]
    pub fn draw_line_body(
        &mut self,
        cx: f32,
        cy: f32,
        heading: f32,
        span: f32,
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
        rgb: [f32; 3],
        fog: f32,
        glyph_override: u16,
        hue_on: bool,
        hue: &[f32; 9],
    ) {
        let (x0, y0) = FlockState::to_world(cx, cy, heading, span, u0, v0);
        let (x1, y1) = FlockState::to_world(cx, cy, heading, span, u1, v1);
        self.draw_line(x0, y0, x1, y1, rgb, fog, glyph_override, hue_on, hue);
    }

    /// Monomorphized, zero-allocation creature shape rasterizer forwarding to `shape_creature_bounds`.
    #[inline]
    pub fn shape_creature<F>(
        &mut self,
        cx: f32,
        cy: f32,
        span: f32,
        heading: f32,
        id: i32,
        pad: f32,
        light: f32,
        tilt: f32,
        fog: f32,
        time: f32,
        shimmer: f32,
        sparkle: f32,
        hue_on: bool,
        hue: &[f32; 9],
        probe_fn: F,
    ) where
        F: FnMut(f32, f32, f32, f32, &mut InkSample) -> bool,
    {
        self.shape_creature_bounds(
            cx, cy, span, heading, id, pad, -pad, pad, -pad, pad, light, tilt, fog, time, shimmer,
            sparkle, hue_on, hue, probe_fn,
        );
    }

    /// Monomorphized, zero-allocation creature shape rasterizer with tight local OBB bounds,
    /// incremental `(u, v)` stepping, corner skipping, and zero-libm fast math.
    #[inline]
    pub fn shape_creature_bounds<F>(
        &mut self,
        cx: f32,
        cy: f32,
        span: f32,
        heading: f32,
        id: i32,
        _pad: f32,
        u_min: f32,
        u_max: f32,
        v_min: f32,
        v_max: f32,
        light: f32,
        tilt: f32,
        fog: f32,
        time: f32,
        shimmer: f32,
        sparkle: f32,
        hue_on: bool,
        hue: &[f32; 9],
        mut probe_fn: F,
    ) where
        F: FnMut(f32, f32, f32, f32, &mut InkSample) -> bool,
    {
        if self.cols == 0
            || self.rows == 0
            || self.cw <= 0.0
            || self.ch <= 0.0
            || span <= 1e-6
            || u_min > u_max
            || v_min > v_max
        {
            return;
        }
        let cw = self.cw;
        let ch = self.ch;
        let cols = self.cols;
        let rows = self.rows;

        let cos_h = fast_cos(heading);
        let sin_h = fast_sin(heading);

        let u_c = 0.5 * (u_min + u_max);
        let v_c = 0.5 * (v_min + v_max);
        let u_h = 0.5 * (u_max - u_min);
        let v_h = 0.5 * (v_max - v_min);
        let box_cx = cx + (u_c * cos_h - v_c * sin_h) * span;
        let box_cy = cy + (u_c * sin_h + v_c * cos_h) * span;
        let abs_cos = cos_h.abs();
        let abs_sin = sin_h.abs();
        let rx = (u_h * abs_cos + v_h * abs_sin) * span;
        let ry = (u_h * abs_sin + v_h * abs_cos) * span;
        let cell_pad = cw.max(ch);

        let c_min = ((box_cx - rx - cell_pad) / cw).floor().max(0.0) as isize;
        let c_max = ((box_cx + rx + cell_pad) / cw)
            .floor()
            .min((cols as isize - 1) as f32) as isize;
        let r_min = ((box_cy - ry - cell_pad) / ch).floor().max(0.0) as isize;
        let r_max = ((box_cy + ry + cell_pad) / ch)
            .floor()
            .min((rows as isize - 1) as f32) as isize;

        if c_min > c_max || r_min > r_max {
            return;
        }

        let inv_span = 1.0 / span;
        let cos_inv = cos_h * inv_span;
        let sin_inv = sin_h * inv_span;
        let du_col = cw * cos_inv;
        let dv_col = -cw * sin_inv;
        let du_row = ch * sin_inv;
        let dv_row = ch * cos_inv;

        let dwx_s = [-0.25 * cw, 0.25 * cw, -0.25 * cw, 0.25 * cw];
        let dwy_s = [-0.20 * ch, -0.20 * ch, 0.22 * ch, 0.22 * ch];
        let du_s = [
            dwx_s[0] * cos_inv + dwy_s[0] * sin_inv,
            dwx_s[1] * cos_inv + dwy_s[1] * sin_inv,
            dwx_s[2] * cos_inv + dwy_s[2] * sin_inv,
            dwx_s[3] * cos_inv + dwy_s[3] * sin_inv,
        ];
        let dv_s = [
            dwy_s[0] * cos_inv - dwx_s[0] * sin_inv,
            dwy_s[1] * cos_inv - dwx_s[1] * sin_inv,
            dwy_s[2] * cos_inv - dwx_s[2] * sin_inv,
            dwy_s[3] * cos_inv - dwx_s[3] * sin_inv,
        ];

        let sub_pad = 0.36 * (cw + ch) * inv_span;
        let u_lo = u_min - sub_pad;
        let u_hi = u_max + sub_pad;
        let v_lo = v_min - sub_pad;
        let v_hi = v_max + sub_pad;

        let time_6 = (time * 6.0).floor() as i32;
        let inv_d09 = span / (cw * 0.9);
        let shimmer_base = time * 2.2 + tilt + heading * 2.0;
        let bg_r = self.bg_r;
        let bg_g = self.bg_g;
        let bg_b = self.bg_b;

        let total = cols * rows;
        let cell_flag = &mut self.cell_flag[..total];
        let cell_fill = &mut self.cell_fill[..total];
        let cell_color = &mut self.cell_color[..total];
        let cell_glyph = &mut self.cell_glyph[..total];

        let mut ink = InkSample::EMPTY;

        let wx_start = (c_min as f32 + 0.5) * cw;
        let mut wy0 = (r_min as f32 + 0.5) * ch;
        let dx_start = wx_start - cx;
        let dy_start = wy0 - cy;
        let mut u_row = dx_start * cos_inv + dy_start * sin_inv;
        let mut v_row = dy_start * cos_inv - dx_start * sin_inv;

        for row in r_min..=r_max {
            let row_off = (row as usize) * cols;
            let mut u0 = u_row;
            let mut v0 = v_row;
            let mut wx0 = wx_start;

            for col in c_min..=c_max {
                if u0 < u_lo || u0 > u_hi || v0 < v_lo || v0 > v_hi {
                    u0 += du_col;
                    v0 += dv_col;
                    wx0 += cw;
                    continue;
                }

                let cur_u0 = u0;
                let cur_v0 = v0;
                let cur_wx0 = wx0;
                u0 += du_col;
                v0 += dv_col;
                wx0 += cw;

                ink.glyphs = &[];
                ink.au = cur_u0;
                ink.av = cur_v0;
                let u_hit = probe_fn(cur_u0, cur_v0, cur_wx0, wy0, &mut ink);

                let mut hit_count: i32 = if u_hit { 1 } else { 0 };
                let mut r_c = ink.r;
                let mut g_c = ink.g;
                let mut b_c = ink.b;
                let kind = ink.kind;
                let glyphs = ink.glyphs;
                let au = ink.au;
                let av = ink.av;

                for s in 0..4 {
                    let u = cur_u0 + du_s[s];
                    let v = cur_v0 + dv_s[s];
                    let wx = cur_wx0 + dwx_s[s];
                    let wy = wy0 + dwy_s[s];
                    ink.glyphs = &[];
                    ink.au = u;
                    ink.av = v;
                    if probe_fn(u, v, wx, wy, &mut ink) {
                        if hit_count == 0 {
                            r_c = ink.r;
                            g_c = ink.g;
                            b_c = ink.b;
                        }
                        hit_count += 1;
                    }
                }

                if hit_count == 0 {
                    continue;
                }

                let cov = hit_count as f32 * 0.2;
                let idx = row_off + (col as usize);
                let solid = u_hit && hit_count >= 3;

                if !solid && cell_flag[idx] == CELL_FILL {
                    continue;
                }

                if hue_on {
                    let (hr, hg, hb) = apply_hue(r_c, g_c, b_c, true, hue);
                    r_c = hr;
                    g_c = hg;
                    b_c = hb;
                }

                let mut lum_mul =
                    light * (1.0 + (fast_hash3_f32(col as i32, row as i32, time_6) - 0.5) * 0.06);
                if solid && kind == INK_SHIMMER {
                    lum_mul *=
                        1.0 - 0.4 * shimmer + shimmer * fast_sin(shimmer_base + au * 9.0 + av * 6.0);
                }
                r_c *= lum_mul;
                g_c *= lum_mul;
                b_c *= lum_mul;

                let hx = (au * inv_d09 + 0.5).floor() as i32;
                let hy = (av * inv_d09 + 0.5).floor() as i32;
                let et = fast_hash3_u32(hx, hy, id);

                if !solid {
                    let rim = if hit_count >= 3 { GLYPH_BS } else { GLYPH_WS };
                    cell_flag[idx] = CELL_CHAR;
                    cell_color[idx] = fast_fade_rgb(
                        r_c,
                        g_c,
                        b_c,
                        bg_r,
                        bg_g,
                        bg_b,
                        (fog + 0.55 - 0.45 * cov).min(1.0),
                    );
                    cell_glyph[idx] = rim[((et >> 8) as usize) % rim.len()];
                    continue;
                }

                if kind == INK_TINT {
                    if cell_flag[idx] == CELL_FILL {
                        continue;
                    }
                    let has_custom = !glyphs.is_empty();
                    let g_slice = if has_custom { glyphs } else { GLYPH_NS };
                    cell_flag[idx] = CELL_CHAR;
                    cell_color[idx] = fast_fade_rgb(r_c, g_c, b_c, bg_r, bg_g, bg_b, fog);
                    cell_glyph[idx] = if has_custom {
                        g_slice[((et >> 8) as usize) % g_slice.len()]
                    } else {
                        let lum = (0.3 * r_c + 0.59 * g_c + 0.11 * b_c) / 255.0;
                        let ci = ((lum * g_slice.len() as f32).floor() as isize)
                            .clamp(0, g_slice.len() as isize - 1)
                            as usize;
                        g_slice[ci]
                    };
                    continue;
                }

                cell_flag[idx] = CELL_FILL;
                let qt = if sparkle > 0.0
                    && (kind == INK_SHELL
                        || kind == INK_GLOW
                        || kind == INK_SHIMMER
                        || kind == INK_PLAIN)
                {
                    let q_z = (time * 2.4 + ((et % 997) as f32) * (1.0 / 97.0)).floor() as i32;
                    fast_hash3_f32(et as i32, q_z, 7)
                } else {
                    1.0
                };

                if kind == INK_SHELL {
                    cell_fill[idx] = fast_fade_rgb(
                        r_c,
                        g_c,
                        b_c,
                        bg_r,
                        bg_g,
                        bg_b,
                        (0.62 + fog * 0.38).min(1.0),
                    );
                    let g_slice = if !glyphs.is_empty() { glyphs } else { GLYPH_IE };
                    cell_color[idx] = if qt < sparkle {
                        SPARKLE_PALETTE[(et as usize) % 3]
                    } else {
                        fast_fade_rgb(r_c, g_c, b_c, bg_r, bg_g, bg_b, fog)
                    };
                    cell_glyph[idx] = g_slice[((et >> 8) as usize) % g_slice.len()];
                    continue;
                }

                if kind == INK_GLOW {
                    cell_fill[idx] =
                        fast_fade_rgb(r_c * 0.58, g_c * 0.58, b_c * 0.58, bg_r, bg_g, bg_b, fog);
                    let g_slice = if !glyphs.is_empty() { glyphs } else { GLYPH_GLOW };
                    cell_color[idx] = if qt < sparkle {
                        SPARKLE_PALETTE[(et as usize) % 3]
                    } else {
                        fast_fade_rgb(
                            (r_c * 1.05 + 50.0).min(255.0),
                            (g_c * 1.05 + 50.0).min(255.0),
                            (b_c * 1.05 + 50.0).min(255.0),
                            bg_r,
                            bg_g,
                            bg_b,
                            fog,
                        )
                    };
                    cell_glyph[idx] = g_slice[((et >> 8) as usize) % g_slice.len()];
                    continue;
                }

                let nt = fast_fade_rgb(r_c, g_c, b_c, bg_r, bg_g, bg_b, fog);
                cell_fill[idx] = nt;
                let kt = ((nt >> 16) & 255) as f32;
                let et_g = ((nt >> 8) & 255) as f32;
                let it_b = (nt & 255) as f32;

                let (g_slice, bt, vt, st) = match kind {
                    INK_DARK => (
                        if !glyphs.is_empty() { glyphs } else { GLYPH_DARK },
                        kt * 1.6 + 44.0,
                        et_g * 1.6 + 40.0,
                        it_b * 1.6 + 36.0,
                    ),
                    INK_RIM => (
                        if !glyphs.is_empty() { glyphs } else { GLYPH_CS },
                        kt * 1.7 + 34.0,
                        et_g * 1.7 + 30.0,
                        it_b * 1.7 + 30.0,
                    ),
                    INK_DEEP => (
                        if !glyphs.is_empty() { glyphs } else { GLYPH_DS },
                        kt * 0.4,
                        et_g * 0.4,
                        it_b * 0.4,
                    ),
                    _ => (
                        if !glyphs.is_empty() { glyphs } else { GLYPH_IE },
                        kt * 0.42,
                        et_g * 0.42,
                        it_b * 0.42,
                    ),
                };

                let ch_out = if !glyphs.is_empty() || (kind != INK_PLAIN && kind != INK_SHIMMER) {
                    g_slice[((et >> 8) as usize) % g_slice.len()]
                } else {
                    let lum = (0.3 * kt + 0.59 * et_g + 0.11 * it_b) / 255.0;
                    let jitter = ((et >> 4) % 3) as isize - 1;
                    let base_idx = ((1.0 - lum) * (g_slice.len() as f32 - 0.01)).floor() as isize;
                    let ci = (base_idx + jitter).clamp(0, g_slice.len() as isize - 1) as usize;
                    g_slice[ci]
                };
                cell_glyph[idx] = ch_out;

                let sp_prob = if kind == INK_SHIMMER {
                    sparkle
                } else if kind == INK_PLAIN {
                    sparkle * (1.0 / 3.0)
                } else {
                    0.0
                };
                cell_color[idx] = if qt < sp_prob {
                    SPARKLE_PALETTE[(et as usize) % 3]
                } else {
                    fast_pack_rgb(bt, vt, st)
                };
            }

            u_row += du_row;
            v_row += dv_row;
            wy0 += ch;
        }
    }
}
