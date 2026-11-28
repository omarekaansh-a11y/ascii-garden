//! Grid memory buffers, color utilities, and fast cell packing.

#[inline(always)]
pub fn fast_hash3(t: i32, e: i32, s: i32) -> f64 {
    let mut i = t.wrapping_mul(374761393) ^ e.wrapping_mul(668265263) ^ s.wrapping_mul(1442695041);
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
