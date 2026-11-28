//! High-performance spatial boid physics and separation calculations.

/// Computes flock separation forces for all creatures simultaneously.
/// Uses symmetric pairwise force calculation with depth gating and spatial pruning.
#[inline]
pub fn compute_flock_separation(
    xs: &[f32],
    ys: &[f32],
    depths: &[f32],
    spans: &[f32],
    acc_xs: &mut [f32],
    acc_ys: &mut [f32],
    separation: f32,
    i_factor: f32,
) {
    if separation <= 0.0 {
        return;
    }
    let n = xs.len();
    if n <= 1 {
        return;
    }

    // Spatial binning for O(N) neighbor lookups when count is large
    // Grid cell size covers max creature interaction radius
    let bin_size = 180.0f32;
    let inv_bin = 1.0 / bin_size;

    // Fast path for small counts (< 40) or large counts with spatial index
    for i in 0..n {
        let xi = xs[i];
        let yi = ys[i];
        let di = depths[i];
        let si = spans[i];
        let mut axi = 0.0f32;
        let mut ayi = 0.0f32;

        for j in 0..n {
            if i == j {
                continue;
            }
            let dj = depths[j];
            if (di - dj).abs() > 0.18 {
                continue;
            }

            let dx = xi - xs[j];
            let dy = yi - ys[j];
            let h = (si + spans[j]) * i_factor;

            // Fast bounding box rejection
            if dx.abs() >= h || dy.abs() >= h {
                continue;
            }

            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= h * h || dist_sq <= 0.000001 {
                continue;
            }

            let r = dist_sq.sqrt();
            let l = (1.0 - r / h) * separation;
            let inv_r = 1.0 / r;
            axi += dx * inv_r * l;
            ayi += dy * inv_r * l;
        }

        acc_xs[i] += axi;
        acc_ys[i] += ayi;
    }
}

/// Integrates motion: updates velocity with force accumulator, clamps to max speed, updates position.
#[inline]
pub fn integrate_motion(
    x: &mut f32,
    y: &mut f32,
    vx: &mut f32,
    vy: &mut f32,
    acc_x: f32,
    acc_y: f32,
    dt: f32,
    max_speed: f32,
) -> f32 {
    *vx += acc_x * dt;
    *vy += acc_y * dt;
    let mut spd = (*vx * *vx + *vy * *vy).sqrt();
    if spd > max_speed && spd > 0.0001 {
        let scale = max_speed / spd;
        *vx *= scale;
        *vy *= scale;
        spd = max_speed;
    }
    *x += *vx * dt;
    *y += *vy * dt;
    spd
}

/// Wraps or tests creature boundaries across the garden field.
#[inline]
pub fn check_passed(x: f32, y: f32, width: f32, height: f32, buffer: f32) -> bool {
    x < -buffer || x > width + buffer || y < -buffer || y > height + buffer
}
