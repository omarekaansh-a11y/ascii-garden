//! Zero-allocation Rust simulation and rendering for all 4 flying species:
//! - 0: Butterflies (`gs`)
//! - 3: Dragonflies (`rn`)
//! - 5: Cranes (`Rs`)
//! - 8: Fireflies (`G_firefly`)

use std::f32::consts::{PI, TAU};

use crate::fast_math::{fast_atan2, fast_cos, fast_pow_01, fast_sin};
use crate::raster::GardenGrid;
use crate::sim_types::{
    fast_hash3, FlockState, InkSample, TuningParams, INK_DARK, INK_DEEP, INK_PLAIN, INK_RIM,
    INK_SHELL, INK_SHIMMER, INK_TINT,
};

pub const SPECIES_BUTTERFLIES: u8 = 0;
pub const SPECIES_DRAGONFLIES: u8 = 3;
pub const SPECIES_CRANES: u8 = 5;
pub const SPECIES_FIREFLIES: u8 = 8;

#[inline(always)]
fn fract_pos(t: f32) -> f32 {
    t - t.floor()
}

#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
fn in_ellipse(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> bool {
    let ox = (x - cx) / rx;
    let oy = (y - cy) / ry;
    ox * ox + oy * oy <= 1.0
}

const GLYPH_DASH: &[u16] = &[b'-' as u16];
const GLYPH_BSLASH: &[u16] = &[b'\\' as u16];
const GLYPH_PIPE: &[u16] = &[b'|' as u16];
const GLYPH_SLASH: &[u16] = &[b'/' as u16];

#[inline(always)]
fn orientation_glyph_slice(angle: f32) -> &'static [u16] {
    let mut e = angle % PI;
    if e < 0.0 {
        e += PI;
    }
    if e < PI / 8.0 || e >= 7.0 * PI / 8.0 {
        GLYPH_DASH
    } else if e < 3.0 * PI / 8.0 {
        GLYPH_BSLASH
    } else if e < 5.0 * PI / 8.0 {
        GLYPH_PIPE
    } else {
        GLYPH_SLASH
    }
}

// ============================================================================
// Compile-time LUT math helpers (pure arithmetic const fn)
// ============================================================================

const LUT_LEN: usize = 129;

const fn const_sin(x: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let mut t = x % TAU;
    if t > PI {
        t -= TAU;
    } else if t < -PI {
        t += TAU;
    }
    let mut sign = 1.0;
    if t < 0.0 {
        t = -t;
        sign = -1.0;
    }
    if t > FRAC_PI_2 {
        t = PI - t;
    }
    let t2 = t * t;
    let mut term = t;
    let mut sum = t;
    let mut n = 1usize;
    while n <= 9 {
        let denom = ((2 * n) * (2 * n + 1)) as f64;
        term = -term * t2 / denom;
        sum += term;
        n += 1;
    }
    sign * sum
}

const fn const_cos(x: f64) -> f64 {
    const_sin(x + std::f64::consts::FRAC_PI_2)
}

const fn const_ln(mut x: f64) -> f64 {
    use std::f64::consts::{LN_2, SQRT_2};
    let inv_sqrt2 = 1.0 / SQRT_2;
    let mut k: i32 = 0;
    while x > SQRT_2 {
        x *= 0.5;
        k += 1;
    }
    while x < inv_sqrt2 {
        x *= 2.0;
        k -= 1;
    }
    let u = (x - 1.0) / (x + 1.0);
    let u2 = u * u;
    let mut term = u;
    let mut sum = u;
    let mut denom = 3.0;
    let mut n = 0usize;
    while n < 10 {
        term *= u2;
        sum += term / denom;
        denom += 2.0;
        n += 1;
    }
    2.0 * sum + (k as f64) * LN_2
}

const fn const_exp(x: f64) -> f64 {
    use std::f64::consts::LN_2;
    let k_f = x / LN_2;
    let k = if k_f >= 0.0 {
        (k_f + 0.5) as i32
    } else {
        (k_f - 0.5) as i32
    };
    let r = x - (k as f64) * LN_2;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut n = 1usize;
    while n <= 16 {
        term *= r / (n as f64);
        sum += term;
        n += 1;
    }
    let mut i = 0;
    if k > 0 {
        while i < k {
            sum *= 2.0;
            i += 1;
        }
    } else if k < 0 {
        while i < -k {
            sum *= 0.5;
            i += 1;
        }
    }
    sum
}

const fn const_pow(x: f64, exp: f64) -> f64 {
    if x <= 0.0 {
        0.0
    } else {
        const_exp(exp * const_ln(x))
    }
}

#[inline(always)]
fn lut_interp_129(lut: &[f32; LUT_LEN], t: f32) -> f32 {
    let f = t * 128.0;
    let idx = (f as usize).min(127);
    let frac = f - (idx as f32);
    lut[idx] + (lut[idx + 1] - lut[idx]) * frac
}

// ============================================================================
// Butterfly geometry constants (`ut`, `as`, `us`, `fe`, `ds`)
// ============================================================================

struct ButterflyWing {
    from: f32,
    inv_span: f32,
}

const BUTTERFLY_FORE: ButterflyWing = ButterflyWing {
    from: -0.3,
    inv_span: 1.0 / (1.0 - (-0.3)),
};

const BUTTERFLY_HIND: ButterflyWing = ButterflyWing {
    from: -1.45,
    inv_span: 1.0 / (0.15 - (-1.45)),
};

const fn build_butterfly_lut(reach: f64, peak: f64, round: f64, scallop: f64) -> [f32; LUT_LEN] {
    let mut lut = [0.0f32; LUT_LEN];
    let mut idx = 1usize;
    while idx < LUT_LEN - 1 {
        let s = (idx as f64) / 128.0;
        let i = if s < peak {
            s / peak * 0.5
        } else {
            0.5 + (s - peak) / (1.0 - peak) * 0.5
        };
        let base = reach * const_pow(const_sin(std::f64::consts::PI * i), round);
        let val = if scallop != 0.0 {
            base * (1.0 - scallop * (0.5 + 0.5 * const_cos(s * std::f64::consts::PI * 14.0)))
        } else {
            base
        };
        lut[idx] = val as f32;
        idx += 1;
    }
    lut
}

pub(crate) const BUTTERFLY_FORE_LUT: [f32; LUT_LEN] = build_butterfly_lut(0.56, 0.55, 0.5, 0.0);
pub(crate) const BUTTERFLY_HIND_LUT: [f32; LUT_LEN] = build_butterfly_lut(0.44, 0.48, 0.42, 0.04);

#[inline(always)]
fn butterfly_body_width(b: f32) -> f32 {
    if b > 0.17 || b < -0.32 {
        0.0
    } else if b > 0.11 {
        let d = b - 0.14;
        (0.03 * 0.03 - d * d).max(0.0).sqrt()
    } else if b > -0.04 {
        0.034
    } else {
        0.03 * (1.0 - 0.6 * ((-0.04 - b) / 0.28))
    }
}

#[inline(always)]
fn sample_butterfly_wing(
    w: &ButterflyWing,
    lut: &[f32; LUT_LEN],
    e: f32,
    s: f32,
    s_sq: f32,
) -> Option<(f32, f32)> {
    let ang = fast_atan2(e, s);
    let norm = (ang - w.from) * w.inv_span;
    if norm <= 0.0 || norm >= 1.0 {
        return None;
    }
    let reach = lut_interp_129(lut, norm);
    if reach <= 0.0 {
        return None;
    }
    let dist_sq = e * e + s_sq;
    if dist_sq > reach * reach {
        return None;
    }
    let dist = dist_sq.sqrt();
    Some((norm, dist / reach))
}

// ============================================================================
// Dragonfly geometry & palette constants (`zs`, `Ks`, `Xs`)
// ============================================================================

struct DragonflyWing {
    u: f32,
    v: f32,
    sin_a: f32,
    cos_a: f32,
    inv_len: f32,
}

const fn build_dragon_wing(u: f32, v: f32, angle: f64, length: f64) -> DragonflyWing {
    DragonflyWing {
        u,
        v,
        sin_a: const_sin(angle) as f32,
        cos_a: const_cos(angle) as f32,
        inv_len: (1.0 / length) as f32,
    }
}

const DRAGONFLY_FORE: DragonflyWing = build_dragon_wing(0.11, 0.02, 0.08, 0.5);
const DRAGONFLY_HIND: DragonflyWing = build_dragon_wing(0.06, 0.02, -0.05, 0.48);

const fn build_dragon_lut(width: f64, broad: f64) -> [f32; LUT_LEN] {
    let mut lut = [0.0f32; LUT_LEN];
    let mut idx = 0usize;
    while idx < LUT_LEN {
        let r = (idx as f64) / 128.0;
        let one_m_r = 1.0 - r;
        let s = const_sin(std::f64::consts::PI * (0.1 + 0.9 * r));
        let val = width * const_pow(s, 0.45) * (1.0 + broad * one_m_r * one_m_r);
        lut[idx] = val as f32;
        idx += 1;
    }
    lut
}

pub(crate) const DRAGON_FORE_LUT: [f32; LUT_LEN] = build_dragon_lut(0.062, 0.0);
pub(crate) const DRAGON_HIND_LUT: [f32; LUT_LEN] = build_dragon_lut(0.07, 0.5);

const DF_MODE_HOVER: u8 = 0;
const DF_MODE_DART: u8 = 1;
const DF_MODE_CRUISE: u8 = 2;

const GLYPH_HASH_EIGHT: &[u16] = &[b'#' as u16, b'8' as u16];
const GLYPH_EQ: &[u16] = &[b'=' as u16];
const GLYPH_COLON_EQ: &[u16] = &[b':' as u16, b'=' as u16];
const GLYPH_HASH: &[u16] = &[b'#' as u16];
const GLYPH_STAR_PLUS: &[u16] = &[b'*' as u16, b'+' as u16];
const GLYPH_PLUS: &[u16] = &[b'+' as u16];
const GLYPH_DOT: &[u16] = &[b'.' as u16];

#[inline(always)]
fn sample_dragonfly_wing(
    w: &DragonflyWing,
    lut: &[f32; LUT_LEN],
    c: f32,
    s_scaled: f32,
) -> Option<(f32, f32)> {
    let i = c - w.u;
    let n = s_scaled - w.v;
    let r = (i * w.sin_a + n * w.cos_a) * w.inv_len;
    if !(r >= 0.0 && r <= 1.0) {
        return None;
    }
    let h = i * w.cos_a - n * w.sin_a;
    let l = lut_interp_129(lut, r);
    if l <= 0.0 || h.abs() > l {
        None
    } else {
        Some((r, h / l))
    }
}

// ============================================================================
// Crane geometry constants (`Ts`, `Hs`, `Ps`, `Os`)
// ============================================================================

const CRANE_LT: f32 = 0.045;
const CRANE_XE: f32 = 0.25;
const CRANE_BE: f32 = 0.5;
const CRANE_FT: [f32; 3] = [236.0, 238.0, 242.0];
const CRANE_VE: [f32; 3] = [32.0, 32.0, 38.0];
const CRANE_KS: [f32; 3] = [78.0, 78.0, 92.0];
const CRANE_ES: [f32; 3] = [226.0, 36.0, 36.0];
const CRANE_IS: [f32; 3] = [14.0, 12.0, 16.0];
const CRANE_AS: [f32; 3] = [255.0, 252.0, 246.0];
const CRANE_LS: [f32; 3] = [196.0, 196.0, 150.0];
const CRANE_FS: [f32; 3] = [60.0, 60.0, 66.0];
const CRANE_CROWN_FG: [f32; 3] = [255.0, 214.0, 200.0];

#[inline(always)]
fn crane_wing_pose(phase: f32, glide: f32, fold_flap: bool) -> (f32, f32, f32, f32) {
    if !fold_flap {
        let e = fast_pow_01(0.5 + 0.5 * fast_cos(phase), 0.8);
        let s = (0.25 + 0.75 * (e * (1.0 - glide) + glide)).max(0.12);
        return (s, s, 0.0, 0.0);
    }
    const WT: f32 = 0.6;
    const SE: f32 = 0.85;
    const KE: f32 = -0.6;
    let e = fract_pos(phase / TAU);
    let (mut i, n, a, mut lift) = if e < WT {
        let r = e / WT;
        let ease = 0.5 - 0.5 * fast_cos(PI * r);
        (
            lerp(SE, KE, ease),
            -0.12 * fast_sin(PI * r),
            0.0,
            fast_sin(PI * r),
        )
    } else {
        let r = (e - WT) / (1.0 - WT);
        let ease = 0.5 - 0.5 * fast_cos(PI * r);
        (
            lerp(KE, SE, ease),
            1.05 * fast_sin(PI * r),
            0.45 * fast_sin(PI * r),
            0.0,
        )
    };
    i = lerp(i, 0.1, glide);
    let sweep = lerp(n, 0.0, glide);
    let arm = fast_cos(i);
    let sign_i = if i == 0.0 { 1.0 } else { i.signum() };
    let hand = fast_cos(i + sign_i * a * (1.0 - glide)).max(0.2);
    lift *= 1.0 - glide;
    (arm, hand, sweep, lift)
}

#[inline(always)]
fn sample_crane_wing(t: f32, e: f32) -> Option<(f32, f32)> {
    if !(CRANE_LT..=CRANE_BE).contains(&e) {
        return None;
    }
    let s = (e - CRANE_LT) * (1.0 / (CRANE_BE - CRANE_LT));
    let i = 0.12 + 0.03 * s - 0.09 * s * s;
    let mut n = (-0.075 + 0.03 * s) * 1.2;
    if s < 0.78 {
        n += 0.012 * (0.5 + 0.5 * fast_cos(s * (TAU * 9.0)));
    }
    let a = if s > 0.72 {
        lerp(n, i - 0.015, fast_pow_01((s - 0.72) * (1.0 / 0.28), 1.4))
    } else {
        n
    };
    if t > i || t < a {
        return None;
    }
    let q = (t - a) / (i - a);
    if s > 0.78 && q < 0.92 && fract_pos(q * 6.0) < 0.24 {
        return None;
    }
    Some((s, q))
}

// ============================================================================
// Lifecycle hooks: init_creature, enter_creature
// ============================================================================

#[inline]
pub fn init_creature(flock: &mut FlockState, idx: usize, tuning: &TuningParams, entered: bool) {
    match flock.species {
        SPECIES_BUTTERFLIES => {
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.open_amt[idx] = 1.0;
            flock.glide[idx] = 0.0;
            flock.until[idx] = 0.0;
            flock.fa[idx] = 0.0;
            flock.fb[idx] = 0.0;
        }
        SPECIES_DRAGONFLIES => {
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.mode[idx] = DF_MODE_HOVER;
            flock.until[idx] = 0.0;
            flock.fa[idx] = 0.0;
        }
        SPECIES_CRANES => {
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.fa[idx] = 0.8 + 0.4 * (fast_hash3(flock.id[idx], 5, 9) as f32);
            flock.glide[idx] = 0.0;
            flock.until[idx] = 0.0;
        }
        SPECIES_FIREFLIES => {
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.open_amt[idx] = 0.0;
            flock.mode[idx] = 0;
            flock.until[idx] = flock.rand_range(0.0, 1.5);
            flock.startled_until[idx] = 0.0;
        }
        _ => {}
    }
    if entered {
        enter_creature(flock, idx, tuning);
    }
}

#[inline]
pub fn enter_creature(flock: &mut FlockState, idx: usize, _tuning: &TuningParams) {
    match flock.species {
        SPECIES_BUTTERFLIES => {
            flock.fa[idx] = 0.0;
            flock.fb[idx] = 0.0;
        }
        SPECIES_DRAGONFLIES => {
            flock.mode[idx] = DF_MODE_HOVER;
            flock.until[idx] = flock.time + flock.rand_range(0.0, 0.6);
            flock.fa[idx] = flock.course;
        }
        SPECIES_FIREFLIES => {
            flock.mode[idx] = 0;
            flock.until[idx] = flock.time + flock.rand_range(0.5, 2.0);
            flock.heading[idx] = flock.course;
        }
        _ => {}
    }
}

// ============================================================================
// Physics & AI step: step_flyers
// ============================================================================

pub fn step_flyers(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    let n = flock.id.len();
    if n == 0 && flock.species != SPECIES_FIREFLIES {
        return;
    }

    match flock.species {
        SPECIES_BUTTERFLIES => {
            flock.separate_all(tuning, 0.42);
            let now = flock.time;
            let flutter = tuning.p0;
            let glide_param = tuning.p1;
            let flap_rate = tuning.p2;
            let dt_sqrt = dt.sqrt();
            let glide_blend = (dt * 6.0).min(1.0);

            for idx in 0..n {
                let depth = flock.depth[idx];
                let a = flock.cruise(tuning, depth);
                let target_h = flock.heading_at(tuning, flock.bias[idx]);

                let mut ax = (fast_cos(target_h) * a - flock.vx[idx]) * tuning.grip;
                let mut ay = (fast_sin(target_h) * a - flock.vy[idx]) * tuning.grip;

                let r_flut = dt_sqrt
                    * 520.0
                    * 1.3
                    * flutter
                    * (1.0 - 0.8 * flock.glide[idx])
                    * (0.5 + 0.5 * depth);
                let rx = flock.rand01() * 2.0 - 1.0;
                let ry = flock.rand01() * 2.0 - 1.0;
                flock.fa[idx] += -flock.fa[idx] * 3.0 * dt + rx * r_flut;
                flock.fb[idx] += -flock.fb[idx] * 3.0 * dt + ry * r_flut;
                ax += flock.fa[idx] + flock.acc_x[idx];
                ay += flock.fb[idx] + flock.acc_y[idx];

                let h_thrust = (-fast_sin(flock.phase[idx])).max(0.0) * (1.0 - flock.glide[idx]);
                let h_cur = flock.heading[idx];
                ax += fast_cos(h_cur) * h_thrust * a * 1.4;
                ay += fast_sin(h_cur) * h_thrust * a * 1.4;

                let spd = flock.move_creature(idx, dt, a * 2.2, ax, ay);
                let pad = flock.span[idx];
                if flock.passed(idx, pad) {
                    flock.reenter(idx, tuning);
                    enter_creature(flock, idx, tuning);
                }
                if spd > 12.0 {
                    let vel_h = fast_atan2(flock.vy[idx], flock.vx[idx]);
                    flock.face_creature(idx, dt, 7.0, vel_h);
                }
                if flock.glide[idx] < 0.5
                    && now > flock.until[idx]
                    && spd > a * 0.5
                    && flock.rand01() < 0.35 * glide_param * dt
                {
                    flock.until[idx] = now + flock.rand_range(0.5, 1.4);
                }
                let goal_glide = if now < flock.until[idx] { 1.0 } else { 0.0 };
                flock.glide[idx] += (goal_glide - flock.glide[idx]) * glide_blend;

                let c = (spd / (a * 2.0)).clamp(0.0, 1.0);
                flock.phase[idx] += dt
                    * TAU
                    * 2.6
                    * flap_rate
                    * (0.8 + 0.6 * c)
                    * (1.0 - 0.9 * flock.glide[idx]);
                let d = fast_pow_01(0.5 + 0.5 * fast_cos(flock.phase[idx]), 0.8);
                flock.open_amt[idx] =
                    0.1 + 0.9 * (d * (1.0 - flock.glide[idx]) + 0.96 * flock.glide[idx]);
            }
        }

        SPECIES_DRAGONFLIES => {
            flock.separate_all(tuning, 0.42);
            let now = flock.time;
            let hover_p = tuning.p0;
            let cruising_p = tuning.p1;
            let dart_p = tuning.p2;
            let wingbeat_p = tuning.p3;
            let flock_h = flock.heading_at(tuning, 0.0);
            let cos_fh = fast_cos(flock_h);
            let sin_fh = fast_sin(flock_h);
            let cruise_blend = (dt * 0.8).min(1.0);

            for idx in 0..n {
                let a = flock.cruise(tuning, flock.depth[idx]);
                if now >= flock.until[idx] {
                    let prev_mode = flock.mode[idx];
                    let next_mode = match prev_mode {
                        DF_MODE_HOVER => DF_MODE_DART,
                        DF_MODE_DART => {
                            if flock.rand01() < cruising_p {
                                DF_MODE_CRUISE
                            } else {
                                DF_MODE_HOVER
                            }
                        }
                        _ => {
                            if flock.rand01() < 0.35 {
                                DF_MODE_DART
                            } else {
                                DF_MODE_HOVER
                            }
                        }
                    };
                    flock.mode[idx] = next_mode;
                    match next_mode {
                        DF_MODE_DART => {
                            flock.until[idx] = now + flock.rand_range(0.15, 0.45);
                            if prev_mode == DF_MODE_CRUISE {
                                flock.fa[idx] = flock.heading[idx]
                                    + flock.rand_range(-0.4, 0.4) * (tuning.spread + 0.2);
                            }
                        }
                        DF_MODE_CRUISE => {
                            flock.until[idx] = now + flock.rand_range(1.2, 4.5);
                            flock.fa[idx] = flock_h
                                + flock.bias[idx] * tuning.spread
                                + flock.rand_range(-0.5, 0.5) * tuning.spread;
                        }
                        _ => {
                            let u_rnd = (1.0 - flock.rand01()).max(1e-7);
                            let dur = (-u_rnd.ln() * 0.7).clamp(0.15, 3.0) * hover_p;
                            flock.until[idx] = now + dur;
                            flock.fa[idx] = flock_h
                                + flock.bias[idx] * tuning.spread * 0.5
                                + flock.rand_range(-1.0, 1.0) * tuning.spread * 1.6;
                        }
                    }
                }

                let mut ax = flock.acc_x[idx];
                let mut ay = flock.acc_y[idx];
                match flock.mode[idx] {
                    DF_MODE_DART => {
                        let aim = flock.fa[idx];
                        ax += (fast_cos(aim) * a * 4.0 * dart_p - flock.vx[idx]) * 10.0;
                        ay += (fast_sin(aim) * a * 4.0 * dart_p - flock.vy[idx]) * 10.0;
                    }
                    DF_MODE_CRUISE => {
                        flock.fa[idx] += flock.rand_range(-1.0, 1.0) * dt * 1.2;
                        flock.fa[idx] +=
                            (flock_h + flock.bias[idx] * tuning.spread - flock.fa[idx]) * cruise_blend;
                        let aim = flock.fa[idx];
                        ax += (fast_cos(aim) * a * 1.8 - flock.vx[idx]) * 3.0;
                        ay += (fast_sin(aim) * a * 1.8 - flock.vy[idx]) * 3.0;
                    }
                    _ => {
                        ax += (cos_fh * a * 0.25 - flock.vx[idx]) * (4.0 * tuning.grip);
                        ay += (sin_fh * a * 0.25 - flock.vy[idx]) * (4.0 * tuning.grip);
                        let idf = flock.id[idx] as f32;
                        ax += fast_cos(now * 3.0 + idf) * 40.0;
                        ay += fast_sin(now * 4.3 + idf * 2.0) * 40.0;
                    }
                }

                flock.move_creature(idx, dt, a * 4.5 * dart_p, ax, ay);
                let pad = flock.span[idx];
                if flock.passed(idx, pad) {
                    flock.reenter(idx, tuning);
                    enter_creature(flock, idx, tuning);
                }

                if flock.mode[idx] == DF_MODE_CRUISE {
                    let vel_h = fast_atan2(flock.vy[idx], flock.vx[idx]);
                    flock.face_creature(idx, dt, 4.0, vel_h);
                } else {
                    let rate = if flock.mode[idx] == DF_MODE_DART {
                        14.0
                    } else {
                        2.5
                    };
                    flock.face_creature(idx, dt, rate, flock.fa[idx]);
                }
                flock.phase[idx] += dt * TAU * 7.0 * wingbeat_p;
            }
        }

        SPECIES_CRANES => {
            flock.separate_all(tuning, 0.45);
            let now = flock.time;
            let wingbeat_p = tuning.p0;
            let glide_p = tuning.p1;
            let glide_blend = (dt * 3.0).min(1.0);

            for idx in 0..n {
                let a = flock.cruise(tuning, flock.depth[idx]);
                let o = flock.heading_at(tuning, flock.bias[idx]);

                let ax = (fast_cos(o) * a - flock.vx[idx]) * tuning.grip + flock.acc_x[idx];
                let ay = (fast_sin(o) * a - flock.vy[idx]) * tuning.grip + flock.acc_y[idx];

                flock.move_creature(idx, dt, a * 1.6, ax, ay);
                let pad = flock.span[idx];
                if flock.passed(idx, pad) {
                    flock.reenter(idx, tuning);
                    enter_creature(flock, idx, tuning);
                }
                flock.face_creature(idx, dt, 2.0, o);

                if flock.glide[idx] < 0.5
                    && now > flock.until[idx]
                    && flock.rand01() < 0.25 * glide_p * dt
                {
                    flock.until[idx] = now + flock.rand_range(1.0, 2.5);
                }
                let goal_glide = if now < flock.until[idx] { 1.0 } else { 0.0 };
                flock.glide[idx] += (goal_glide - flock.glide[idx]) * glide_blend;

                let pace = flock.fa[idx];
                flock.phase[idx] +=
                    dt * TAU * 1.25 * wingbeat_p * pace * (1.0 - 0.92 * flock.glide[idx]);
            }
        }

        SPECIES_FIREFLIES => {
            let now = flock.time;

            // Prune expired ripples in-place (zero allocation)
            let mut w = 0usize;
            for i in 0..flock.ripple_len {
                let rip = flock.ripples[i];
                let age = now - rip.born;
                if age <= rip.duration && age.abs() <= 30.0 {
                    flock.ripples[w] = rip;
                    w += 1;
                }
            }
            flock.ripple_len = w;

            if n == 0 {
                return;
            }

            flock.separate_all(tuning, 0.35);

            let flash_rate = if tuning.p0 > 0.0 { tuning.p0 } else { 1.0 };
            let hover_pause = tuning.p3;
            let grip = if tuning.grip > 0.0 { tuning.grip } else { 3.0 };
            let pointer_active = flock.viewport_focused && flock.mouse_active;
            let mouse_x = flock.mouse_x;
            let mouse_y = flock.mouse_y;
            let stride = (n / 14).max(1);
            const ATTRACT_RADIUS: f32 = 400.0;
            const ATTRACT_RADIUS2: f32 = ATTRACT_RADIUS * ATTRACT_RADIUS;
            const INV_095: f32 = 1.0 / 0.95;

            for idx in 0..n {
                let is_startled = now < flock.startled_until[idx];

                let omega = TAU * 0.85 * flash_rate * (0.9 + 0.2 * flock.roll[idx]);
                let mut ph = (flock.phase[idx] + dt * omega) % TAU;
                if ph < 0.0 {
                    ph += TAU;
                }
                flock.phase[idx] = ph;

                let s_phase = fast_sin(ph);
                let raw_flash = if s_phase > 0.05 {
                    fast_pow_01((s_phase - 0.05) * INV_095, 1.8)
                } else {
                    0.0
                };
                flock.open_amt[idx] = if is_startled {
                    raw_flash.max(0.95)
                } else {
                    raw_flash
                };

                if now >= flock.until[idx] && !is_startled {
                    let next_hover = if flock.mode[idx] == 0 { 1 } else { 0 };
                    flock.mode[idx] = next_hover;
                    flock.until[idx] = now
                        + if next_hover != 0 {
                            flock.rand_range(0.6, 1.8) * hover_pause
                        } else {
                            flock.rand_range(1.0, 3.0)
                        };
                }

                let a = flock.cruise(tuning, flock.depth[idx]);
                let target_heading = flock.heading_at(tuning, flock.bias[idx]);
                let mut ax = flock.acc_x[idx];
                let mut ay = flock.acc_y[idx];
                let idf = flock.id[idx] as f32;

                if is_startled {
                    let h = flock.heading[idx];
                    ax += (fast_cos(h) * a * 1.6 - flock.vx[idx]) * 5.0;
                    ay += (fast_sin(h) * a * 1.6 - flock.vy[idx]) * 5.0;
                } else {
                    // Sample 14 neighbors evenly for O(1) per-firefly cohesion
                    let tx = flock.x[idx];
                    let ty = flock.y[idx];
                    let start_idx = ((flock.id[idx].max(0) as usize) * 7) % n;
                    let mut group_x = 0.0f32;
                    let mut group_y = 0.0f32;
                    let mut group_count = 0u32;
                    for step in 0..14 {
                        let j = (start_idx + step * stride) % n;
                        if j == idx {
                            continue;
                        }
                        let cdx = flock.x[j] - tx;
                        let cdy = flock.y[j] - ty;
                        if cdx * cdx + cdy * cdy < 48400.0 {
                            group_x += cdx;
                            group_y += cdy;
                            group_count += 1;
                            if group_count >= 4 {
                                break;
                            }
                        }
                    }
                    if group_count > 0 {
                        let inv_gc = 0.32 / (group_count as f32);
                        ax += group_x * inv_gc;
                        ay += group_y * inv_gc;
                    }

                    let mut attracted = false;
                    if pointer_active {
                        let mdx = mouse_x - tx;
                        let mdy = mouse_y - ty;
                        let md2 = mdx * mdx + mdy * mdy;
                        if md2 < ATTRACT_RADIUS2 {
                            attracted = true;
                            let mdist = md2.sqrt();
                            let m_angle = fast_atan2(mdy, mdx);
                            if mdist < 75.0 {
                                let inward_pull = if mdist > 45.0 { 0.28 } else { -0.15 };
                                let swirl_dir = if flock.id[idx] % 2 == 0 { 1.0 } else { -1.0 };
                                let swirl = m_angle + PI * 0.5 * swirl_dir + inward_pull;
                                ax += (fast_cos(swirl) * a * 0.45 - flock.vx[idx]) * 4.5;
                                ay += (fast_sin(swirl) * a * 0.45 - flock.vy[idx]) * 4.5;
                                ax += fast_sin(now * 3.6 + idf) * 22.0;
                                ay += fast_cos(now * 3.1 + idf * 1.3) * 22.0;
                            } else {
                                let pull = (1.2 - mdist / ATTRACT_RADIUS).min(1.0);
                                let spd_t = a * (1.1 + pull * 0.5);
                                ax += (fast_cos(m_angle) * spd_t - flock.vx[idx]) * 4.0;
                                ay += (fast_sin(m_angle) * spd_t - flock.vy[idx]) * 4.0;
                                let inv_d = if mdist > 1e-6 { 1.0 / mdist } else { 0.0 };
                                ax += mdx * inv_d * 18.0 * pull;
                                ay += mdy * inv_d * 18.0 * pull;
                            }
                        }
                    }

                    if !attracted {
                        if flock.mode[idx] != 0 {
                            ax += fast_sin(now * 2.8 + idf) * 16.0;
                            ay += fast_cos(now * 2.2 + idf * 1.6) * 18.0;
                            ax += (fast_cos(target_heading) * a * 0.25 - flock.vx[idx]) * 3.0;
                            ay += (fast_sin(target_heading) * a * 0.25 - flock.vy[idx]) * 3.0;
                        } else {
                            let h = flock.heading[idx];
                            let flutter = fast_sin(now * 7.0 + idf * 2.5) * 14.0;
                            ax += -fast_sin(h) * flutter;
                            ay += fast_cos(h) * flutter;
                            ax += (fast_cos(target_heading) * a * 1.05 - flock.vx[idx]) * grip;
                            ay += (fast_sin(target_heading) * a * 1.05 - flock.vy[idx]) * grip;
                        }
                    }
                }

                let max_spd = a * if is_startled { 2.0 } else { 1.4 };
                let spd = flock.move_creature(idx, dt, max_spd, ax, ay);
                if flock.passed(idx, 40.0) {
                    flock.reenter(idx, tuning);
                    enter_creature(flock, idx, tuning);
                }
                if spd > 6.0 {
                    let (rate, target) = if is_startled {
                        (10.0, flock.heading[idx])
                    } else {
                        (5.0, fast_atan2(flock.vy[idx], flock.vx[idx]))
                    };
                    flock.face_creature(idx, dt, rate, target);
                }
            }
        }

        _ => {}
    }
}

// ============================================================================
// Interaction: tap_flyers & startle_flyers
// ============================================================================

pub fn tap_flyers(flock: &mut FlockState, tuning: &TuningParams, x: f32, y: f32) -> bool {
    if flock.species != SPECIES_FIREFLIES {
        return false;
    }
    flock.push_ripple(x, y, 1.8, 260.0);

    let scatter_mult = tuning.p4;
    if scatter_mult <= 0.01 {
        return true;
    }

    let scare_radius = 210.0 * scatter_mult.clamp(0.4, 1.6);
    let scare_radius2 = scare_radius * scare_radius;
    let inv_scare = 1.0 / scare_radius;
    let n = flock.id.len();
    for idx in 0..n {
        let dx = flock.x[idx] - x;
        let dy = flock.y[idx] - y;
        let d2 = dx * dx + dy * dy;
        if d2 > scare_radius2 {
            continue;
        }
        let dist = if d2 == 0.0 { 1.0 } else { d2.sqrt() };
        let r = 1.0 - dist * inv_scare;
        let inv_d = 1.0 / dist;
        startle_flyers(flock, idx, dx * inv_d, dy * inv_d, r, tuning);
    }
    true
}

#[inline]
pub fn startle_flyers(
    flock: &mut FlockState,
    idx: usize,
    dx: f32,
    dy: f32,
    r: f32,
    tuning: &TuningParams,
) {
    match flock.species {
        SPECIES_BUTTERFLIES => {
            let a = r * 420.0 * flock.depth[idx];
            flock.vx[idx] += dx * a;
            flock.vy[idx] += dy * a;
            flock.startled_until[idx] = flock.time + flock.rand_range(0.6, 1.2);
            flock.until[idx] = 0.0;
        }
        SPECIES_DRAGONFLIES => {
            flock.mode[idx] = DF_MODE_DART;
            flock.fa[idx] = flock.heading_at(tuning, flock.bias[idx]);
            flock.until[idx] = flock.time + 0.25 + 0.3 * r;
            flock.startled_until[idx] = flock.until[idx];
        }
        SPECIES_CRANES => {
            let h = r * 420.0 * flock.depth[idx];
            flock.vx[idx] += dx * h;
            flock.vy[idx] += dy * h;
            flock.startled_until[idx] = flock.time + flock.rand_range(0.6, 1.2);
        }
        SPECIES_FIREFLIES => {
            let scatter_mult = tuning.p4;
            if scatter_mult <= 0.01 {
                return;
            }
            let scatter_angle = fast_atan2(dy, dx) + (flock.rand01() - 0.5) * 0.25;
            let scatter_speed = (170.0 + 140.0 * r) * flock.depth[idx] * scatter_mult;
            flock.vx[idx] = fast_cos(scatter_angle) * scatter_speed;
            flock.vy[idx] = fast_sin(scatter_angle) * scatter_speed;
            flock.heading[idx] = scatter_angle;
            flock.mode[idx] = 0;
            flock.startled_until[idx] = flock.time + 0.65 * scatter_mult.clamp(0.3, 1.5);
            flock.until[idx] = flock.startled_until[idx] + 0.5;
            flock.phase[idx] = PI * 0.5;
            flock.open_amt[idx] = 1.0;
        }
        _ => {}
    }
}

// ============================================================================
// Rendering: draw_flyers
// ============================================================================

pub fn draw_flyers(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    cw: f32,
    ch: f32,
    hue_on: bool,
    hue: &[f32; 9],
    theme_dark: bool,
) {
    let n = flock.id.len();
    let time = flock.time;
    let shimmer = tuning.shimmer;
    let sparkle = tuning.sparkle;
    let fog_tuning = tuning.fog;
    let trail = tuning.trail;

    match flock.species {
        SPECIES_BUTTERFLIES => {
            let contrast = GardenGrid::contrast_rgb(theme_dark);
            let o_body = cw * 0.4;
            let l_ang: f32 = -0.3 + 1.3 * 0.55;
            let c_shed_u = 0.06 + fast_sin(l_ang) * 0.56 * 0.95;
            let d_shed_base = fast_cos(l_ang) * 0.56 * 0.95;

            for idx in 0..n {
                let s = flock.span[idx];
                let open = flock.open_amt[idx];
                let i_open = open.max(0.08);
                let inv_i = 1.0 / i_open;
                let cx = flock.x[idx];
                let cy = flock.y[idx];
                let phase = flock.phase[idx];
                let sin_phase = fast_sin(phase);
                let heading_draw = flock.heading[idx] + 0.06 * sin_phase;
                let depth = flock.depth[idx];
                let id = flock.id[idx];
                let fog = GardenGrid::fog_for(depth, fog_tuning);
                let v_bound = (0.64 * i_open).max(0.08).max(o_body / s.max(1.0) + 0.01);

                grid.shape_creature_bounds(
                    cx,
                    cy,
                    s,
                    heading_draw,
                    id,
                    0.75,
                    -0.45,
                    0.45,
                    -v_bound,
                    v_bound,
                    0.6 + 0.4 * open,
                    open * 3.0,
                    fog,
                    time,
                    shimmer,
                    sparkle,
                    hue_on,
                    hue,
                    |b, g, _wx, _wy, ink: &mut InkSample| {
                        if b < -0.44 || b > 0.44 {
                            return false;
                        }
                        let p = g.abs();
                        let k = butterfly_body_width(b);
                        if k > 0.0 && p * s <= (k * s).max(o_body) {
                            return ink.set(30.0, 30.0, 42.0, INK_DARK, &[]);
                        }
                        let m_coord = p * inv_i;
                        if m_coord > 0.62 {
                            return false;
                        }
                        let m_sq = m_coord * m_coord;
                        let (y_wing, t_w, r_w) = if let Some((t, r)) = sample_butterfly_wing(
                            &BUTTERFLY_FORE,
                            &BUTTERFLY_FORE_LUT,
                            b - 0.06,
                            m_coord,
                            m_sq,
                        ) {
                            (0u8, t, r)
                        } else if let Some((t, r)) = sample_butterfly_wing(
                            &BUTTERFLY_HIND,
                            &BUTTERFLY_HIND_LUT,
                            b + 0.02,
                            m_coord,
                            m_sq,
                        ) {
                            (1u8, t, r)
                        } else {
                            return false;
                        };

                        if r_w > 0.86 {
                            if y_wing == 0
                                && r_w < 0.95
                                && (fract_pos(t_w * 5.0) - 0.5).abs() < 0.14
                            {
                                ink.set(236.0, 240.0, 255.0, INK_DEEP, &[])
                            } else {
                                ink.set(22.0, 28.0, 62.0, INK_RIM, &[])
                            }
                        } else if r_w < 0.08 {
                            ink.set(26.0, 44.0, 110.0, INK_RIM, &[])
                        } else if y_wing == 0 && t_w > 0.9 {
                            ink.set(30.0, 50.0, 120.0, INK_RIM, &[])
                        } else {
                            ink.set(
                                50.0 + 70.0 * r_w,
                                135.0 + 60.0 * r_w,
                                255.0,
                                INK_SHIMMER,
                                &[],
                            )
                        }
                    },
                );

                let r_ant = 0.012 * fast_sin(time * 3.0 + id as f32);
                let ant_glyph = if s > 120.0 { b'o' as u16 } else { 0 };
                grid.draw_line_body(
                    cx,
                    cy,
                    heading_draw,
                    s,
                    0.16,
                    -0.012,
                    0.37 + r_ant,
                    -(0.12 + r_ant),
                    contrast,
                    fog,
                    ant_glyph,
                    hue_on,
                    hue,
                );
                grid.draw_line_body(
                    cx,
                    cy,
                    heading_draw,
                    s,
                    0.16,
                    0.012,
                    0.37 + r_ant,
                    0.12 + r_ant,
                    contrast,
                    fog,
                    ant_glyph,
                    hue_on,
                    hue,
                );

                let h_thrust = (-sin_phase).max(0.0) * (1.0 - flock.glide[idx]);
                let d_v = d_shed_base * open;
                let shed_amt = (0.02 + 0.1 * h_thrust) * depth;
                let (wx0, wy0) = FlockState::to_world(cx, cy, heading_draw, s, c_shed_u, -d_v);
                grid.shed_at(wx0, wy0, shed_amt, cw, ch, trail);
                let (wx1, wy1) = FlockState::to_world(cx, cy, heading_draw, s, c_shed_u, d_v);
                grid.shed_at(wx1, wy1, shed_amt, cw, ch, trail);
            }
        }

        SPECIES_DRAGONFLIES => {
            const LE_LEG: [f32; 3] = [40.0, 60.0, 44.0];
            const EYE_FG: [f32; 3] = [10.0, 10.0, 12.0];
            const EYE_BG: [f32; 3] = [240.0, 240.0, 232.0];
            let l_t = (time * 24.0).floor() as i32;
            let r_w = cw * 0.38;
            let sin_fore = DRAGONFLY_FORE.sin_a;
            let cos_fore = DRAGONFLY_FORE.cos_a;
            let sin_hind = DRAGONFLY_HIND.sin_a;
            let cos_hind = DRAGONFLY_HIND.cos_a;
            let ang_y_fore_pos = fast_atan2(cos_fore, sin_fore);
            let ang_y_fore_neg = fast_atan2(-cos_fore, sin_fore);
            let ang_f_fore_pos = fast_atan2(-sin_fore, cos_fore);
            let ang_f_fore_neg = fast_atan2(sin_fore, cos_fore);
            let ang_y_hind_pos = fast_atan2(cos_hind, sin_hind);
            let ang_y_hind_neg = fast_atan2(-cos_hind, sin_hind);
            let ang_f_hind_pos = fast_atan2(-sin_hind, cos_hind);
            let ang_f_hind_neg = fast_atan2(sin_hind, cos_hind);

            for idx in 0..n {
                let s = flock.span[idx];
                let cx = flock.x[idx];
                let cy = flock.y[idx];
                let heading = flock.heading[idx];
                let depth = flock.depth[idx];
                let id = flock.id[idx];
                let phase = flock.phase[idx];
                let fog = GardenGrid::fog_for(depth, fog_tuning);

                let a = 0.86 + 0.14 * fast_cos(phase);
                let o = 0.86 + 0.14 * fast_cos(phase + 1.7);
                let inv_a = 1.0 / a;
                let inv_o = 1.0 / o;
                let h_sh = fract_pos(phase / TAU);
                let r_min_body = r_w / s.max(1e-6);

                // Precompute wing vein orientation glyphs outside the pixel probe loop
                let y_fore_pos = orientation_glyph_slice(heading + ang_y_fore_pos);
                let y_fore_neg = orientation_glyph_slice(heading + ang_y_fore_neg);
                let f_fore_pos = orientation_glyph_slice(heading + ang_f_fore_pos);
                let f_fore_neg = orientation_glyph_slice(heading + ang_f_fore_neg);

                let y_hind_pos = orientation_glyph_slice(heading + ang_y_hind_pos);
                let y_hind_neg = orientation_glyph_slice(heading + ang_y_hind_neg);
                let f_hind_pos = orientation_glyph_slice(heading + ang_f_hind_pos);
                let f_hind_neg = orientation_glyph_slice(heading + ang_f_hind_neg);

                for &side in &[-1.0f32, 1.0f32] {
                    grid.draw_line_body(
                        cx,
                        cy,
                        heading,
                        s,
                        0.14,
                        0.03 * side,
                        0.2,
                        0.07 * side,
                        LE_LEG,
                        fog,
                        0,
                        hue_on,
                        hue,
                    );
                    grid.draw_line_body(
                        cx,
                        cy,
                        heading,
                        s,
                        0.1,
                        0.03 * side,
                        0.12,
                        0.08 * side,
                        LE_LEG,
                        fog,
                        0,
                        hue_on,
                        hue,
                    );
                }

                grid.shape_creature_bounds(
                    cx,
                    cy,
                    s,
                    heading,
                    id,
                    0.74,
                    -0.76,
                    0.24,
                    -0.58,
                    0.58,
                    0.92 + 0.08 * a,
                    0.0,
                    fog,
                    time,
                    shimmer,
                    sparkle,
                    hue_on,
                    hue,
                    |c, d, _wx, _wy, ink: &mut InkSample| {
                        if c < -0.75 || c > 0.23 {
                            return false;
                        }
                        let u = d.abs();
                        let b = (c - 0.12) * (1.0 / 0.07);
                        let g = u * (1.0 / 0.046);
                        if b * b + g * g <= 1.0 {
                            return if fract_pos((c + u) * 22.0) < 0.5 {
                                ink.set(96.0, 232.0, 130.0, INK_DARK, GLYPH_HASH_EIGHT)
                            } else {
                                ink.set(28.0, 70.0, 44.0, INK_DARK, GLYPH_HASH_EIGHT)
                            };
                        }
                        if c < 0.06 && c > -0.74 {
                            let p = (0.017 - 0.006 * ((0.06 - c) * 1.25)).max(r_min_body);
                            if u <= p {
                                if c < -0.66 {
                                    return ink.set(18.0, 40.0, 28.0, INK_RIM, &[]);
                                }
                                let k = fract_pos(c * 20.0);
                                return if k < 0.1 {
                                    ink.set(200.0, 255.0, 220.0, INK_DARK, GLYPH_DASH)
                                } else if k < 0.45 {
                                    ink.set(50.0, 220.0, 120.0, INK_DARK, GLYPH_EQ)
                                } else {
                                    ink.set(24.0, 72.0, 46.0, INK_DARK, GLYPH_COLON_EQ)
                                };
                            }
                        }

                        let (m_s, x_w, y_ch, f_ch) = if let Some((ms, xw)) =
                            sample_dragonfly_wing(&DRAGONFLY_FORE, &DRAGON_FORE_LUT, c, u * inv_a)
                        {
                            if d >= 0.0 {
                                (ms, xw, y_fore_pos, f_fore_pos)
                            } else {
                                (ms, xw, y_fore_neg, f_fore_neg)
                            }
                        } else if let Some((ms, xw)) =
                            sample_dragonfly_wing(&DRAGONFLY_HIND, &DRAGON_HIND_LUT, c, u * inv_o)
                        {
                            if d >= 0.0 {
                                (ms, xw, y_hind_pos, f_hind_pos)
                            } else {
                                (ms, xw, y_hind_neg, f_hind_neg)
                            }
                        } else {
                            return false;
                        };

                        if m_s > 0.82 && m_s < 0.9 && x_w > 0.35 {
                            return ink.set(176.0, 70.0, 40.0, INK_DARK, GLYPH_HASH);
                        }
                        if x_w > 0.72 {
                            return ink.set(236.0, 168.0, 70.0, INK_TINT, y_ch);
                        }
                        if (m_s - h_sh).abs() < 0.05
                            && fast_hash3((c * 60.0).round() as i32, (d * 60.0).round() as i32, l_t)
                                > 0.45
                        {
                            return ink.set(255.0, 255.0, 255.0, INK_TINT, GLYPH_STAR_PLUS);
                        }
                        let x_vein = (x_w + 0.15).abs() < 0.09
                            || (x_w - 0.35).abs() < 0.07
                            || x_w < -0.85
                            || m_s > 0.97;
                        let v_vein = fract_pos(m_s * 9.0) < 0.09;
                        if x_vein {
                            let slice = if v_vein { GLYPH_PLUS } else { y_ch };
                            ink.set(226.0, 236.0, 214.0, INK_TINT, slice)
                        } else if v_vein {
                            ink.set(226.0, 236.0, 214.0, INK_TINT, f_ch)
                        } else if m_s < 0.18 {
                            ink.set(90.0, 220.0, 140.0, INK_SHELL, GLYPH_DOT)
                        } else if fast_hash3(
                            (c * 50.0).round() as i32,
                            (d * 50.0).round() as i32,
                            id,
                        ) > 0.6
                        {
                            ink.set(226.0, 236.0, 214.0, INK_TINT, GLYPH_DOT)
                        } else {
                            false
                        }
                    },
                );

                if 0.068 * s >= cw {
                    for &side in &[-1.0f32, 1.0f32] {
                        let (ex, ey) = FlockState::to_world(cx, cy, heading, s, 0.2, 0.034 * side);
                        grid.draw_spot(ex, ey, 0x25CF, EYE_FG, EYE_BG, fog, hue_on, hue);
                    }
                }
                if flock.mode[idx] == DF_MODE_DART {
                    grid.shed_at(cx, cy, 0.06 * depth, cw, ch, trail);
                }
            }
        }

        SPECIES_CRANES => {
            let fold_flap = tuning.flag0;

            for idx in 0..n {
                let (arm, hand, sweep, lift) =
                    crane_wing_pose(flock.phase[idx], flock.glide[idx], fold_flap);
                let i_span = flock.span[idx] * (1.0 + 0.025 * lift);
                let cx = flock.x[idx];
                let cy = flock.y[idx];
                let heading = flock.heading[idx];
                let depth = flock.depth[idx];
                let id = flock.id[idx];
                let fog = GardenGrid::fog_for(depth, fog_tuning);

                let o_neck = (cw * 0.45 / i_span).max(0.018);
                let r_head = (cw * 0.6 / i_span).max(0.032);
                let r_head_sq = r_head * r_head;
                let s_elbow = CRANE_LT + (CRANE_XE - CRANE_LT) * arm;
                let sin_sw = fast_sin(sweep);
                let cos_sw = fast_cos(sweep);
                let inv_arm = 1.0 / arm;
                let inv_hand = 1.0 / hand;
                let wing_reach = if fold_flap {
                    s_elbow + (CRANE_BE - CRANE_XE) * hand * cos_sw + 0.12 * sin_sw.abs()
                } else {
                    CRANE_LT + (CRANE_BE - CRANE_LT) * arm
                };
                let u_max = 0.56f32.max(0.45 + r_head);
                let v_bound = (wing_reach + 0.08).max(r_head + 0.02);

                for &side in &[-1.0f32, 1.0f32] {
                    grid.draw_line_body(
                        cx,
                        cy,
                        heading,
                        i_span,
                        -0.2,
                        0.014 * side,
                        -0.62,
                        0.022 * side,
                        CRANE_FS,
                        fog,
                        0,
                        hue_on,
                        hue,
                    );
                }
                grid.draw_line_body(
                    cx,
                    cy,
                    heading,
                    i_span,
                    0.47,
                    0.0,
                    0.6,
                    0.0,
                    CRANE_LS,
                    fog,
                    0,
                    hue_on,
                    hue,
                );

                grid.shape_creature_bounds(
                    cx,
                    cy,
                    i_span,
                    heading,
                    id,
                    0.66,
                    -0.52,
                    u_max,
                    -v_bound,
                    v_bound,
                    0.82 + 0.18 * arm,
                    0.0,
                    fog,
                    time,
                    shimmer,
                    sparkle,
                    hue_on,
                    hue,
                    |h, l, _wx, _wy, ink: &mut InkSample| {
                        let c = l.abs();
                        let dh = h - 0.44;
                        if dh * dh + c * c < r_head_sq {
                            return ink.set(CRANE_VE[0], CRANE_VE[1], CRANE_VE[2], INK_RIM, &[]);
                        }
                        if h > 0.12 && h < 0.43 && c < o_neck {
                            return if h > 0.28 {
                                ink.set(CRANE_KS[0], CRANE_KS[1], CRANE_KS[2], INK_RIM, &[])
                            } else {
                                ink.set(CRANE_FT[0], CRANE_FT[1], CRANE_FT[2], INK_PLAIN, &[])
                            };
                        }
                        if h >= -0.27 && h <= -0.11 {
                            let tail_ry = 0.045 + 0.4 * fast_pow_01((-0.12 - h).max(0.0), 1.2);
                            if in_ellipse(h, c, -0.19, 0.0, 0.08, tail_ry) {
                                return ink.set(
                                    CRANE_FT[0],
                                    CRANE_FT[1],
                                    CRANE_FT[2],
                                    INK_PLAIN,
                                    &[],
                                );
                            }
                        }
                        if h >= -0.16 && h <= 0.16 && c <= 0.055 && in_ellipse(h, c, 0.0, 0.0, 0.16, 0.055) {
                            return ink.set(CRANE_FT[0], CRANE_FT[1], CRANE_FT[2], INK_PLAIN, &[]);
                        }
                        if c <= CRANE_LT {
                            return false;
                        }
                        let n_dx = h - 0.03;
                        let a_dy = c - s_elbow;
                        let hh = -n_dx * sin_sw + a_dy * cos_sw;
                        let (d_w, u_w) = if c <= s_elbow || hh < 0.0 {
                            (h, CRANE_LT + (c - CRANE_LT) * inv_arm)
                        } else {
                            (0.03 + n_dx * cos_sw + a_dy * sin_sw, CRANE_XE + hh * inv_hand)
                        };
                        let (s_w, q_w) = match sample_crane_wing(d_w, u_w) {
                            Some(sq) => sq,
                            None => return false,
                        };
                        if q_w < 0.42 && s_w < 0.7 {
                            return ink.set(CRANE_VE[0], CRANE_VE[1], CRANE_VE[2], INK_RIM, &[]);
                        }
                        let b = 0.9 + 0.1 * q_w;
                        ink.set(
                            CRANE_FT[0] * b,
                            CRANE_FT[1] * b,
                            CRANE_FT[2] * b,
                            INK_PLAIN,
                            &[],
                        )
                    },
                );

                let (sx, sy) = FlockState::to_world(cx, cy, heading, i_span, 0.445, 0.0);
                grid.draw_spot(
                    sx,
                    sy,
                    b'@' as u16,
                    CRANE_CROWN_FG,
                    CRANE_ES,
                    fog,
                    hue_on,
                    hue,
                );
                if 0.064 * i_span >= cw * 1.2 {
                    let h_eye = (cw / i_span).max(0.032);
                    for &side in &[-1.0f32, 1.0f32] {
                        let (ex, ey) =
                            FlockState::to_world(cx, cy, heading, i_span, 0.44, h_eye * side);
                        grid.draw_spot(ex, ey, 0x25CF, CRANE_AS, CRANE_IS, fog, hue_on, hue);
                    }
                }
            }
        }

        SPECIES_FIREFLIES => {
            // 1. Tap ripples
            let ripple_color = if theme_dark {
                [235.0, 245.0, 90.0]
            } else {
                [160.0, 185.0, 40.0]
            };
            const WAVE_SPEED: f32 = 140.0;
            const OFFSETS: [f32; 3] = [0.0, 0.18, 0.36];

            for ri in 0..flock.ripple_len {
                let rip = flock.ripples[ri];
                let age = time - rip.born;
                if age < 0.0 || age > rip.duration {
                    continue;
                }
                let max_radius = if rip.power > 1.0 { rip.power } else { 260.0 };

                for (wi, &off) in OFFSETS.iter().enumerate() {
                    let w_age = age - off;
                    if w_age <= 0.0 {
                        continue;
                    }
                    let r = w_age * WAVE_SPEED;
                    if r > max_radius {
                        continue;
                    }
                    let life = w_age / rip.duration;
                    let ease_in = (w_age / 0.12).min(1.0);
                    let decay = fast_pow_01(1.0 - life, 2.2);
                    let amp = ease_in * decay * (1.0 - (wi as f32) * 0.2);
                    if amp <= 0.02 {
                        continue;
                    }
                    let rip_fog = (1.0 - amp * 1.05).max(0.0);

                    if r < 8.0 {
                        grid.draw_dot(rip.x - r, rip.y, 0x00B7, ripple_color, rip_fog, hue_on, hue);
                        grid.draw_dot(rip.x + r, rip.y, 0x00B7, ripple_color, rip_fog, hue_on, hue);
                        grid.draw_dot(
                            rip.x,
                            rip.y - r * 0.75,
                            0x00B7,
                            ripple_color,
                            rip_fog,
                            hue_on,
                            hue,
                        );
                        grid.draw_dot(
                            rip.x,
                            rip.y + r * 0.75,
                            0x00B7,
                            ripple_color,
                            rip_fog,
                            hue_on,
                            hue,
                        );
                    } else {
                        let count = ((TAU * r) / (cw * 1.3)).floor().max(8.0) as usize;
                        let inv_count = 1.0 / (count as f32);
                        for k in 0..count {
                            let theta = (k as f32) * inv_count * TAU;
                            let px = rip.x + fast_cos(theta) * r;
                            let py = rip.y + fast_sin(theta) * (r * 0.75);
                            let glyph = if k % 3 == 0 {
                                b'*' as u16
                            } else if k % 2 == 0 {
                                0x00B7
                            } else {
                                b'.' as u16
                            };
                            grid.draw_dot(px, py, glyph, ripple_color, rip_fog, hue_on, hue);
                        }
                    }
                }
            }

            // 2. Fireflies
            let glow_radius = tuning.p2;
            let r1 = [(-cw, 0.0), (cw, 0.0), (0.0, -ch), (0.0, ch)];
            let r2 = [
                (-cw, -ch),
                (cw, -ch),
                (-cw, ch),
                (cw, ch),
                (-cw * 2.0, 0.0),
                (cw * 2.0, 0.0),
                (0.0, -ch * 2.0),
                (0.0, ch * 2.0),
            ];

            for idx in 0..n {
                let flash = flock.open_amt[idx];
                let depth = flock.depth[idx];
                let fog = GardenGrid::fog_for(depth, fog_tuning);
                let x = flock.x[idx];
                let y = flock.y[idx];
                let id = flock.id[idx];
                let is_yellow = id % 2 == 0;

                let (body_color, head_color, lantern_color, lantern_bg, halo_color, wing_color) =
                    match (is_yellow, theme_dark) {
                        (true, true) => (
                            [85.0, 75.0, 45.0],
                            [90.0, 80.0, 48.0],
                            [
                                255.0,
                                (210.0 + 45.0 * flash).round(),
                                (25.0 + 60.0 * (1.0 - flash)).round(),
                            ],
                            [
                                (145.0 * flash + 35.0).round(),
                                (110.0 * flash + 25.0).round(),
                                10.0,
                            ],
                            [255.0, 235.0, 60.0],
                            [190.0, 185.0, 140.0],
                        ),
                        (true, false) => (
                            [105.0, 90.0, 50.0],
                            [115.0, 98.0, 55.0],
                            [220.0, (165.0 + 50.0 * flash).round(), 20.0],
                            [250.0, 238.0, 160.0],
                            [225.0, 180.0, 30.0],
                            [140.0, 130.0, 90.0],
                        ),
                        (false, true) => (
                            [65.0, 82.0, 55.0],
                            [70.0, 88.0, 55.0],
                            [
                                (180.0 + 75.0 * flash).round(),
                                255.0,
                                (55.0 * (1.0 - flash * 0.7)).round(),
                            ],
                            [
                                (40.0 + 130.0 * flash).round(),
                                (65.0 + 175.0 * flash).round(),
                                (15.0 * (1.0 - flash)).round(),
                            ],
                            [180.0, 250.0, 60.0],
                            [165.0, 190.0, 155.0],
                        ),
                        (false, false) => (
                            [75.0, 95.0, 60.0],
                            [85.0, 105.0, 65.0],
                            [
                                (130.0 + 55.0 * flash).round(),
                                (195.0 + 30.0 * flash).round(),
                                30.0,
                            ],
                            [215.0, 240.0, 150.0],
                            [140.0, 195.0, 30.0],
                            [110.0, 140.0, 100.0],
                        ),
                    };

                if depth < 0.28 {
                    let lantern_glyph = if flash > 0.45 { 0x2022 } else { 0x00B7 };
                    grid.draw_spot(x, y, lantern_glyph, lantern_color, lantern_bg, fog, hue_on, hue);
                    if flash > 0.3 {
                        let h_fog = (1.0 - flash * 0.45 * depth).max(0.0);
                        grid.draw_dot(x, y - ch, b'.' as u16, halo_color, h_fog, hue_on, hue);
                    }
                    continue;
                }

                let h_cur = flock.heading[idx];
                let sin_h = fast_sin(h_cur);
                let cos_h = fast_cos(h_cur);
                let nx = -sin_h;
                let ny = cos_h;

                // 1. Thorax / Body
                grid.draw_dot(x, y, b'o' as u16, body_color, fog + 0.06, hue_on, hue);

                // 2. Head
                let head_x = x + cos_h * (cw * 0.85);
                let head_y = y + sin_h * (ch * 0.85);
                grid.draw_dot(head_x, head_y, 0x00B7, head_color, fog + 0.12, hue_on, hue);

                // 3. Micro-wings
                let flap = fast_sin(time * 24.0 + (id as f32) * 3.0);
                let (wing_l, wing_r) = if flap > 0.0 {
                    (b'\\' as u16, b'/' as u16)
                } else {
                    (b'-' as u16, b'-' as u16)
                };
                grid.draw_dot(
                    x + nx * (cw * 0.78),
                    y + ny * (ch * 0.65),
                    wing_l,
                    wing_color,
                    fog + 0.38,
                    hue_on,
                    hue,
                );
                grid.draw_dot(
                    x - nx * (cw * 0.78),
                    y - ny * (ch * 0.65),
                    wing_r,
                    wing_color,
                    fog + 0.38,
                    hue_on,
                    hue,
                );

                // 4. Lantern
                let lx = x - cos_h * (cw * 0.8);
                let ly = y - sin_h * (ch * 0.8);
                let lantern_glyph = if flash > 0.45 {
                    0x25CF
                } else if flash > 0.18 {
                    0x2022
                } else {
                    0x00B7
                };
                grid.draw_spot(lx, ly, lantern_glyph, lantern_color, lantern_bg, fog, hue_on, hue);

                // 5. Bioluminescent halo
                if flash > 0.15 {
                    let halo_power = flash * glow_radius * depth;
                    let fog1 = (1.0 - halo_power * 0.85).max(0.0);
                    if fog1 < 0.96 {
                        let g1 = if flash > 0.65 { 0x00B7 } else { b'.' as u16 };
                        for &(ox, oy) in &r1 {
                            grid.draw_dot(lx + ox, ly + oy, g1, halo_color, fog1, hue_on, hue);
                        }
                    }

                    if depth > 0.65 && flash > 0.55 && halo_power > 0.5 {
                        let fog2 = (1.0 - halo_power * 0.42).max(0.0);
                        if fog2 < 0.96 {
                            for &(ox, oy) in &r2 {
                                grid.draw_dot(
                                    lx + ox,
                                    ly + oy,
                                    b'.' as u16,
                                    halo_color,
                                    fog2,
                                    hue_on,
                                    hue,
                                );
                            }
                        }
                    }

                    if flash > 0.3 && depth > 0.4 {
                        grid.shed_at(lx, ly, flash * 0.45 * depth, cw, ch, trail);
                    }
                }
            }
        }

        _ => {}
    }
}
