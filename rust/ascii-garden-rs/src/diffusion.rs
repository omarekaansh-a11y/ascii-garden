//! High-performance heat diffusion and energy field calculation for ASCII Garden.

/// Executes a 2D Laplacian heat diffusion step on the energy grid with exponential temporal decay.
/// Preserves exact mathematical outputs from the original TypeScript/JavaScript engine.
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
    let decay = (-dt * trail_fade).exp() * 0.125;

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
}

/// Applies an radial energy stamp on tap/click events.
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

    for h in r_min..=r_max {
        let h_diff = (h - r) as f32 * 1.4;
        let row_off = (h as usize) * cols;
        for l in l_min..=l_max {
            let l_diff = (l - o) as f32;
            let c = (l_diff * l_diff + h_diff * h_diff).sqrt();
            if c > rad_cutoff {
                continue;
            }
            let idx = row_off + (l as usize);
            let added = amount * (1.0 - c / rad_plus_one);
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
    let i = (x / cw).floor() as i32;
    let n = (y / ch).floor() as i32;
    if i < 0 || n < 0 || i >= cols as i32 || n >= rows as i32 {
        return;
    }
    let idx = (n as usize) * cols + (i as usize);
    energy[idx] = 1.6f32.min(energy[idx] + amount * trail);
}
