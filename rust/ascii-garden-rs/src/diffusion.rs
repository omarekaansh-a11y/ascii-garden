//! High-performance heat diffusion and energy field calculation for ASCII Garden.

/// Executes a 2D Laplacian heat diffusion step on the energy grid with exponential temporal decay.
/// Uses explicit WASM SIMD128 (`f32x4`) on interior rows while preserving exact mathematical outputs.
#[inline]
pub fn diffuse_energy(
    energy: &[f32],
    energy_tmp: &mut [f32],
    cols: usize,
    rows: usize,
    dt: f32,
    trail_fade: f32,
) {
    if cols == 0 || rows == 0 {
        return;
    }
    let len = cols * rows;
    if energy.len() < len || energy_tmp.len() < len {
        return;
    }
    let energy = &energy[..len];
    let energy_tmp = &mut energy_tmp[..len];
    let decay = (-dt * trail_fade).exp() * 0.125;

    if rows < 3 || cols < 3 {
        for r in 0..rows {
            let row_offset = r * cols;
            let up_offset = if r > 0 { (r - 1) * cols } else { row_offset };
            let down_offset = if r < rows - 1 { (r + 1) * cols } else { row_offset };

            for h in 0..cols {
                let l = row_offset + h;
                let c = if h > 0 { energy[l - 1] } else { energy[l] };
                let d = if h < cols - 1 { energy[l + 1] } else { energy[l] };
                let u = energy[up_offset + h];
                let b = energy[down_offset + h];

                energy_tmp[l] = (energy[l] * 4.0 + c + d + u + b) * decay;
            }
        }
        return;
    }

    // Top row (r = 0)
    {
        let row = &energy[0..cols];
        let down = &energy[cols..2 * cols];
        let out = &mut energy_tmp[0..cols];
        out[0] = (row[0] * 6.0 + row[1] + down[0]) * decay;
        for h in 1..(cols - 1) {
            out[h] = (row[h] * 5.0 + row[h - 1] + row[h + 1] + down[h]) * decay;
        }
        let last = cols - 1;
        out[last] = (row[last] * 6.0 + row[last - 1] + down[last]) * decay;
    }

    // Interior rows (1..rows-1): explicit WASM SIMD128 f32x4 vectorization
    #[cfg(target_feature = "simd128")]
    {
        use std::arch::wasm32::{f32x4_add, f32x4_mul, f32x4_splat, v128, v128_load, v128_store};
        let decay_v = f32x4_splat(decay);
        let four_v = f32x4_splat(4.0);
        let interior_end = cols - 1;

        for r in 1..(rows - 1) {
            let up = &energy[(r - 1) * cols..r * cols];
            let row = &energy[r * cols..(r + 1) * cols];
            let down = &energy[(r + 1) * cols..(r + 2) * cols];
            let out = &mut energy_tmp[r * cols..(r + 1) * cols];

            out[0] = (row[0] * 5.0 + row[1] + up[0] + down[0]) * decay;

            let mut h = 1usize;
            while h + 4 <= interior_end {
                unsafe {
                    let rp = row.as_ptr();
                    let c_v = v128_load(rp.add(h) as *const v128);
                    let l_v = v128_load(rp.add(h - 1) as *const v128);
                    let r_v = v128_load(rp.add(h + 1) as *const v128);
                    let u_v = v128_load(up.as_ptr().add(h) as *const v128);
                    let d_v = v128_load(down.as_ptr().add(h) as *const v128);

                    let sum = f32x4_add(
                        f32x4_add(f32x4_mul(c_v, four_v), f32x4_add(l_v, r_v)),
                        f32x4_add(u_v, d_v),
                    );
                    v128_store(out.as_mut_ptr().add(h) as *mut v128, f32x4_mul(sum, decay_v));
                }
                h += 4;
            }

            while h < interior_end {
                out[h] = (row[h] * 4.0 + row[h - 1] + row[h + 1] + up[h] + down[h]) * decay;
                h += 1;
            }

            let last = cols - 1;
            out[last] = (row[last] * 5.0 + row[last - 1] + up[last] + down[last]) * decay;
        }
    }

    #[cfg(not(target_feature = "simd128"))]
    {
        for r in 1..(rows - 1) {
            let up = &energy[(r - 1) * cols..r * cols];
            let row = &energy[r * cols..(r + 1) * cols];
            let down = &energy[(r + 1) * cols..(r + 2) * cols];
            let out = &mut energy_tmp[r * cols..(r + 1) * cols];

            out[0] = (row[0] * 5.0 + row[1] + up[0] + down[0]) * decay;
            for h in 1..(cols - 1) {
                out[h] = (row[h] * 4.0 + row[h - 1] + row[h + 1] + up[h] + down[h]) * decay;
            }
            let last = cols - 1;
            out[last] = (row[last] * 5.0 + row[last - 1] + up[last] + down[last]) * decay;
        }
    }

    // Bottom row (r = rows - 1)
    {
        let r = rows - 1;
        let up = &energy[(r - 1) * cols..r * cols];
        let row = &energy[r * cols..(r + 1) * cols];
        let out = &mut energy_tmp[r * cols..(r + 1) * cols];
        out[0] = (row[0] * 6.0 + row[1] + up[0]) * decay;
        for h in 1..(cols - 1) {
            out[h] = (row[h] * 5.0 + row[h - 1] + row[h + 1] + up[h]) * decay;
        }
        let last = cols - 1;
        out[last] = (row[last] * 6.0 + row[last - 1] + up[last]) * decay;
    }
}

/// Applies a radial energy stamp on tap/click events.
#[inline]
pub fn stamp_energy(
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
    if cols == 0 || rows == 0 || cw <= 0.0 || ch <= 0.0 {
        return;
    }
    let o = (cx / cw).floor() as i32;
    let r = (cy / ch).floor() as i32;

    let r_min = (r - radius).max(0);
    let r_max = (r + radius).min(rows as i32 - 1);
    let l_min = (o - radius).max(0);
    let l_max = (o + radius).min(cols as i32 - 1);

    let rad_plus_one = (radius + 1) as f32;
    let rad_cutoff = radius as f32 + 0.5;
    let inv_rad_plus_one = 1.0 / rad_plus_one;

    for h in r_min..=r_max {
        let h_diff = (h - r) as f32 * 1.4;
        let h_sq = h_diff * h_diff;
        let row_off = (h as usize) * cols;
        for l in l_min..=l_max {
            let l_diff = (l - o) as f32;
            let c_sq = l_diff * l_diff + h_sq;
            if c_sq > rad_cutoff * rad_cutoff {
                continue;
            }
            let c = c_sq.sqrt();
            let idx = row_off + (l as usize);
            let added = amount * (1.0 - c * inv_rad_plus_one);
            energy[idx] = 1.6f32.min(energy[idx] + added);
        }
    }
}

/// Sheds energy into a single cell index.
#[inline]
pub fn shed_energy(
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
    if cols == 0 || rows == 0 || cw <= 0.0 || ch <= 0.0 {
        return;
    }
    let i = (x / cw).floor() as i32;
    let n = (y / ch).floor() as i32;
    if i < 0 || n < 0 || i >= cols as i32 || n >= rows as i32 {
        return;
    }
    let idx = (n as usize) * cols + (i as usize);
    energy[idx] = 1.6f32.min(energy[idx] + amount * trail);
}
