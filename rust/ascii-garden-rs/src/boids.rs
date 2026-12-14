//! High-performance spatial boid physics and separation calculations.

#[cfg(not(target_arch = "wasm32"))]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::cell::UnsafeCell;

use crate::fast_math::{fast_cos, fast_sin};

/// Reusable scratch buffers for O(N) spatial hash separation, eliminating per-call heap allocations.
#[derive(Default, Clone)]
pub struct BoidScratch {
    pub head: Vec<i32>,
    pub next: Vec<i32>,
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static BOID_SCRATCH: RefCell<BoidScratch> = RefCell::new(BoidScratch::default());
}

#[cfg(target_arch = "wasm32")]
struct WasmBoidScratch(UnsafeCell<BoidScratch>);

#[cfg(target_arch = "wasm32")]
// SAFETY: `wasm32-unknown-unknown` without atomics is single-threaded, and
// `compute_flock_separation` does not re-enter itself.
unsafe impl Sync for WasmBoidScratch {}

#[cfg(target_arch = "wasm32")]
static WASM_BOID_SCRATCH: WasmBoidScratch = WasmBoidScratch(UnsafeCell::new(BoidScratch {
    head: Vec::new(),
    next: Vec::new(),
}));

/// Computes flock separation forces for all creatures simultaneously using reusable scratch memory.
/// Uses symmetric pairwise force calculation for small flocks (< 40) and a spatial hash grid for larger flocks.
#[inline]
pub fn compute_flock_separation_with_scratch(
    xs: &[f32],
    ys: &[f32],
    depths: &[f32],
    spans: &[f32],
    acc_xs: &mut [f32],
    acc_ys: &mut [f32],
    separation: f32,
    i_factor: f32,
    scratch: &mut BoidScratch,
) {
    if separation <= 0.0 {
        return;
    }
    let n = xs
        .len()
        .min(ys.len())
        .min(depths.len())
        .min(spans.len())
        .min(acc_xs.len())
        .min(acc_ys.len());
    if n <= 1 {
        return;
    }

    let xs = &xs[..n];
    let ys = &ys[..n];
    let depths = &depths[..n];
    let spans = &spans[..n];
    let acc_xs = &mut acc_xs[..n];
    let acc_ys = &mut acc_ys[..n];

    // Fast symmetric pairwise path for small flocks (< 40)
    if n < 40 {
        for i in 0..n {
            let xi = xs[i];
            let yi = ys[i];
            let di = depths[i];
            let si = spans[i];
            let mut axi = 0.0f32;
            let mut ayi = 0.0f32;

            for j in (i + 1)..n {
                if (di - depths[j]).abs() > 0.18 {
                    continue;
                }
                let dx = xi - xs[j];
                let dy = yi - ys[j];
                let h = (si + spans[j]) * i_factor;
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
                let fx = dx * inv_r * l;
                let fy = dy * inv_r * l;
                axi += fx;
                ayi += fy;
                acc_xs[j] -= fx;
                acc_ys[j] -= fy;
            }
            acc_xs[i] += axi;
            acc_ys[i] += ayi;
        }
        return;
    }

    // Spatial hash grid for O(N) neighbor lookups on larger flocks
    let mut max_span = 1.0f32;
    for &s in spans {
        if s > max_span {
            max_span = s;
        }
    }
    let cell_size = (2.0 * max_span * i_factor).max(32.0);
    let inv_bin = 1.0 / cell_size;

    let num_buckets = (n * 2).next_power_of_two().max(256);
    let mask = num_buckets - 1;
    if scratch.head.len() < num_buckets {
        scratch.head.resize(num_buckets, -1);
    }
    scratch.head[..num_buckets].fill(-1);
    if scratch.next.len() < n {
        scratch.next.resize(n, -1);
    }

    let head = &mut scratch.head[..num_buckets];
    let next = &mut scratch.next[..n];

    #[inline(always)]
    fn hash_cell(cx: i32, cy: i32, mask: usize) -> usize {
        ((cx.wrapping_mul(73856093) ^ cy.wrapping_mul(19349663)) as usize) & mask
    }

    for i in 0..n {
        let cx = (xs[i] * inv_bin).floor() as i32;
        let cy = (ys[i] * inv_bin).floor() as i32;
        let b = hash_cell(cx, cy, mask);
        next[i] = head[b];
        head[b] = i as i32;
    }

    for i in 0..n {
        let xi = xs[i];
        let yi = ys[i];
        let di = depths[i];
        let si = spans[i];
        let cx = (xi * inv_bin).floor() as i32;
        let cy = (yi * inv_bin).floor() as i32;
        let mut axi = 0.0f32;
        let mut ayi = 0.0f32;

        // Deduplicate bucket indices across the 3x3 neighborhood in case of hash collisions
        let mut seen = [usize::MAX; 9];
        let mut seen_len = 0usize;

        for dy_cell in -1..=1 {
            for dx_cell in -1..=1 {
                let b = hash_cell(cx + dx_cell, cy + dy_cell, mask);
                let mut dup = false;
                for &sb in &seen[..seen_len] {
                    if sb == b {
                        dup = true;
                        break;
                    }
                }
                if dup {
                    continue;
                }
                seen[seen_len] = b;
                seen_len += 1;

                let mut j_idx = head[b];
                while j_idx >= 0 {
                    let j = j_idx as usize;
                    j_idx = next[j];
                    if i == j {
                        continue;
                    }
                    if (di - depths[j]).abs() > 0.18 {
                        continue;
                    }
                    let dx = xi - xs[j];
                    let dy = yi - ys[j];
                    let h = (si + spans[j]) * i_factor;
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
            }
        }

        acc_xs[i] += axi;
        acc_ys[i] += ayi;
    }
}

/// Computes flock separation forces for all creatures simultaneously using a reusable scratch buffer.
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
    #[cfg(target_arch = "wasm32")]
    {
        // SAFETY: Single-threaded wasm32 execution; no reentrant calls to `compute_flock_separation`.
        let scratch = unsafe { &mut *WASM_BOID_SCRATCH.0.get() };
        compute_flock_separation_with_scratch(
            xs,
            ys,
            depths,
            spans,
            acc_xs,
            acc_ys,
            separation,
            i_factor,
            scratch,
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        BOID_SCRATCH.with(|cell| {
            let mut scratch = cell.borrow_mut();
            compute_flock_separation_with_scratch(
                xs,
                ys,
                depths,
                spans,
                acc_xs,
                acc_ys,
                separation,
                i_factor,
                &mut scratch,
            );
        });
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

/// Tests whether a creature has passed outside the garden field boundaries.
#[inline]
pub fn check_passed(x: f32, y: f32, width: f32, height: f32, buffer: f32, course: f32) -> bool {
    let cos_c = fast_cos(course);
    let sin_c = fast_sin(course);
    let dir_passed = (cos_c > 0.05 && x > width + buffer)
        || (cos_c < -0.05 && x < -buffer)
        || (sin_c < -0.05 && y < -buffer)
        || (sin_c > 0.05 && y > height + buffer);
    let far_passed =
        x < -3.0 * buffer || x > width + 3.0 * buffer || y < -3.0 * buffer || y > height + 3.0 * buffer;
    dir_passed || far_passed
}
