//! Fast, zero-libm scalar math and color-packing primitives for the WASM hot path.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

const INV_TAU: f32 = 1.0 / TAU;

/// Fast sine approximation using `TAU` range reduction, quarter-wave fold to `[-PI/2, PI/2]`,
/// and an odd 5th-order minimax polynomial (`|err| < 7e-5`, zero `libm::sinf`).
#[inline(always)]
pub fn fast_sin(x: f32) -> f32 {
    let k = (x * INV_TAU + 0.5).floor();
    let mut xr = x - k * TAU;
    if xr > FRAC_PI_2 {
        xr = PI - xr;
    } else if xr < -FRAC_PI_2 {
        xr = -PI - xr;
    }
    let x2 = xr * xr;
    xr * (0.9996949 + x2 * (-0.1656700 + x2 * 0.0075134))
}

/// Fast cosine approximation (`fast_sin(x + FRAC_PI_2)`, zero `libm::cosf`).
#[inline(always)]
pub fn fast_cos(x: f32) -> f32 {
    fast_sin(x + FRAC_PI_2)
}

/// Fast `atan2(y, x)` using octant reduction and a rational polynomial (`|err| < 6e-5`, zero `libm`).
#[inline(always)]
pub fn fast_atan2(y: f32, x: f32) -> f32 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let ax = x.abs();
    let ay = y.abs();
    let (z, offset, sign) = if ax >= ay {
        (ay / ax, 0.0, 1.0)
    } else {
        (ax / ay, FRAC_PI_2, -1.0)
    };
    let z2 = z * z;
    let atan_z = (z * (1.0 + 0.372003 * z2)) / (1.0 + z2 * (0.703384 + 0.043562 * z2));
    let q1 = offset + sign * atan_z;
    let h = if x < 0.0 { PI - q1 } else { q1 };
    if y < 0.0 {
        -h
    } else {
        h
    }
}

/// Fast `x.powf(exp)` for `x >= 0.0` via IEEE-754 `log2`/`exp2` bit manipulation and 3-term polynomials.
/// Returns `0.0` when `x <= 0.0` (zero `libm::powf`).
#[inline(always)]
pub fn fast_pow_01(x: f32, exp: f32) -> f32 {
    if !(x > 0.0) {
        return 0.0;
    }
    let bits = x.to_bits();
    if bits < 0x0080_0000 {
        return 0.0;
    }
    let e = ((bits >> 23) as i32) - 127;
    let m = f32::from_bits((bits & 0x007F_FFFF) | 0x3F80_0000);
    let u = m - 1.0;
    let log2_m = u * (1.423 + u * (-0.582 + u * 0.159));
    let p = exp * (e as f32 + log2_m);
    if p <= -126.0 {
        return 0.0;
    }
    if p >= 127.0 {
        return f32::MAX;
    }
    let kf = p.floor();
    let k = kf as i32;
    let f = p - kf;
    let exp2_f = 1.0 + f * (0.696 + f * (0.225 + f * 0.079));
    let scale = f32::from_bits(((k + 127) as u32) << 23);
    scale * exp2_f
}

/// Deterministic 3D integer hash returning the raw `u32` (zero float conversions).
#[inline(always)]
pub fn fast_hash3_u32(t: i32, e: i32, s: i32) -> u32 {
    let mut i = t
        .wrapping_mul(374761393)
        ^ e.wrapping_mul(668265263)
        ^ s.wrapping_mul(1442695041);
    i = (i ^ ((i as u32) >> 13) as i32).wrapping_mul(1274126177);
    i ^= ((i as u32) >> 16) as i32;
    i as u32
}

/// Deterministic 3D hash normalized into `[0.0, 1.0)` in pure `f32` (zero `f64` conversion).
#[inline(always)]
pub fn fast_hash3_f32(t: i32, e: i32, s: i32) -> f32 {
    (fast_hash3_u32(t, e, s) as f32) * (1.0 / 4294967296.0)
}

/// Fast RGB packer using `+ 0.5` bias truncation instead of `.round()`.
#[inline(always)]
pub fn fast_pack_rgb(r: f32, g: f32, b: f32) -> u32 {
    let ir = (r + 0.5).clamp(0.0, 255.0) as u32;
    let ig = (g + 0.5).clamp(0.0, 255.0) as u32;
    let ib = (b + 0.5).clamp(0.0, 255.0) as u32;
    (ir << 16) | (ig << 8) | ib
}

/// Fast RGB fog lerp + pack using `fast_pack_rgb` (zero `.round()` calls).
#[inline(always)]
pub fn fast_fade_rgb(
    r: f32,
    g: f32,
    b: f32,
    bg_r: f32,
    bg_g: f32,
    bg_b: f32,
    fog: f32,
) -> u32 {
    fast_pack_rgb(
        r + (bg_r - r) * fog,
        g + (bg_g - g) * fog,
        b + (bg_b - b) * fog,
    )
}
