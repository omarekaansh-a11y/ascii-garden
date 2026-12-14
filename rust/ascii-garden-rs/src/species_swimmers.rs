//! Zero-allocation, LLVM-inlined Rust simulation and rendering for swimming & crawling species:
//! - 1: Koi
//! - 2: Jellyfish
//! - 4: Frogs
//! - 6: Crabs
//! - 7: Sea Turtles

use std::f32::consts::{PI, TAU};

use crate::fast_math::{fast_atan2, fast_cos, fast_pow_01, fast_sin};
use crate::raster::GardenGrid;
use crate::sim_types::{
    FlockState, FoodPellet, InkSample, StampEvent, TuningParams, INK_GLOW, INK_PLAIN, INK_RIM,
    INK_SHELL, INK_SHIMMER, INK_TINT,
};

const STARTLE_RADIUS: f32 = 240.0;
const KOI_NODES: usize = 14;
const KOI_FOOD_LIFE: f32 = 14.0;
const KOI_FOOD_MAX: usize = 60;

// -----------------------------------------------------------------------------
// Shared inline math & SDF helpers
// -----------------------------------------------------------------------------

#[inline(always)]
fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
fn angle_diff(a: f32, b: f32) -> f32 {
    let mut s = (b - a) % TAU;
    if s > PI {
        s -= TAU;
    }
    if s < -PI {
        s += TAU;
    }
    s
}

#[inline(always)]
fn fast_hash(t: i32, e: i32, s: i32) -> f32 {
    let mut i = t.wrapping_mul(374761393)
        ^ e.wrapping_mul(668265263)
        ^ s.wrapping_mul(1442695041);
    i = (i ^ ((i as u32 >> 13) as i32)).wrapping_mul(1274126177);
    i ^= (i as u32 >> 16) as i32;
    (i as u32) as f32 * (1.0 / 4294967296.0)
}

#[inline(always)]
fn spot_noise(u: f32, v: f32, cell: f32, rad: f32, seed: i32) -> bool {
    let a = u / cell;
    let o = v / cell;
    let r = a.floor() as i32;
    let h = o.floor() as i32;
    let l = 0.25 + 0.5 * fast_hash(r, h, seed);
    let c = 0.25 + 0.5 * fast_hash(r, h, seed + 11);
    let d = (rad / cell) * (0.6 + 0.6 * fast_hash(r, h, seed + 23));
    let dx = a - (r as f32) - l;
    let dy = o - (h as f32) - c;
    dx * dx + dy * dy < d * d
}

#[inline(always)]
fn in_ellipse(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> bool {
    let dx = (x - cx) / rx;
    let dy = (y - cy) / ry;
    dx * dx + dy * dy <= 1.0
}

#[inline(always)]
fn dist_seg_t_sq_precomp(px: f32, py: f32, ax: f32, ay: f32, ox: f32, oy: f32, inv_l2: f32) -> (f32, f32) {
    let h = (((px - ax) * ox + (py - ay) * oy) * inv_l2).clamp(0.0, 1.0);
    let dx = px - ax - ox * h;
    let dy = py - ay - oy * h;
    (dx * dx + dy * dy, h)
}

#[inline(always)]
fn lut_sample_129(lut: &[f32; 129], x: f32) -> f32 {
    let t = x * 128.0;
    let i = (t as usize).min(127);
    let f = t - (i as f32);
    lut[i] + (lut[i + 1] - lut[i]) * f
}

#[inline(always)]
fn ensure_koi_nodes(flock: &mut FlockState, idx: usize) {
    let needed = (idx + 1) * KOI_NODES * 2;
    if flock.koi_nodes.len() < needed {
        flock.koi_nodes.resize(needed, 0.0);
    }
}

// -----------------------------------------------------------------------------
// Public lifecycle & dispatchers
// -----------------------------------------------------------------------------

pub fn init_creature(flock: &mut FlockState, idx: usize, tuning: &TuningParams, entered: bool) {
    match flock.species {
        1 => {
            // Koi: phase, variety in mode[idx], 14 spine nodes
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            let id = flock.id[idx];
            flock.mode[idx] = (fast_hash(id, 7, 3) * 5.0).floor() as u8;
            ensure_koi_nodes(flock, idx);
        }
        2 => {
            // Jellyfish: phase, open_amt=squeeze, fa=turn
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.open_amt[idx] = 0.0;
            flock.fa[idx] = 0.0;
        }
        4 => {
            // Frogs: mode=leaping(0/1), phase=aim, fa..ff=(s, dur, fromX, fromY, toX, toY)
            flock.mode[idx] = 0;
            flock.until[idx] = 0.0;
            flock.phase[idx] = 0.0;
            flock.fa[idx] = 0.0;
            flock.fb[idx] = 0.5;
            flock.fc[idx] = 0.0;
            flock.fd[idx] = 0.0;
            flock.fe[idx] = 0.0;
            flock.ff[idx] = 0.0;
        }
        6 => {
            // Crabs: mode=running(1/0), phase=gait, fa=facing, fb=alarm, fc=fleeDir, fd=fleeSpeed, fe=fleeFrom
            flock.mode[idx] = 1;
            flock.until[idx] = 0.0;
            flock.fa[idx] = if flock.rand01() < 0.5 { 1.0 } else { -1.0 };
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.fb[idx] = 0.0;
            flock.fc[idx] = 0.0;
            flock.fd[idx] = 0.0;
            flock.fe[idx] = 0.0;
        }
        7 => {
            // Turtles: phase=stroke, startled_until
            flock.phase[idx] = flock.rand_range(0.0, TAU);
            flock.startled_until[idx] = 0.0;
        }
        _ => {}
    }
    if entered {
        enter_creature(flock, idx, tuning);
    }
}

pub fn enter_creature(flock: &mut FlockState, idx: usize, tuning: &TuningParams) {
    match flock.species {
        1 => {
            ensure_koi_nodes(flock, idx);
            let base = idx * KOI_NODES * 2;
            let e = flock.span[idx] / ((KOI_NODES - 1) as f32);
            let x0 = flock.x[idx];
            let y0 = flock.y[idx];
            let ch = flock.heading[idx].cos();
            let sh = flock.heading[idx].sin();
            for s in 0..KOI_NODES {
                let d = e * (s as f32);
                flock.koi_nodes[base + s * 2] = x0 - ch * d;
                flock.koi_nodes[base + s * 2 + 1] = y0 - sh * d;
            }
        }
        4 => {
            flock.mode[idx] = 0;
            flock.fa[idx] = 0.0;
            flock.vx[idx] = 0.0;
            flock.vy[idx] = 0.0;
            let aim = flock.heading_at(tuning, flock.bias[idx]);
            flock.phase[idx] = aim;
            flock.heading[idx] = aim;
            flock.until[idx] = flock.time + flock.rand_range(0.0, 1.5);
        }
        6 => {
            flock.mode[idx] = 1;
            flock.until[idx] = flock.time + flock.rand_range(0.3, 1.2);
            flock.heading[idx] = flock.course - flock.fa[idx] * (PI * 0.5);
        }
        _ => {}
    }
}

pub fn step_swimmers(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    match flock.species {
        1 => step_koi(flock, tuning, dt),
        2 => step_jellyfish(flock, tuning, dt),
        4 => step_frogs(flock, tuning, dt),
        6 => step_crabs(flock, tuning, dt),
        7 => step_turtles(flock, tuning, dt),
        _ => {}
    }
}

pub fn draw_swimmers(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    cw: f32,
    ch: f32,
    hue_on: bool,
    hue: &[f32; 9],
    theme_dark: bool,
) {
    match flock.species {
        1 => draw_koi_all(flock, grid, tuning, cw, ch, hue_on, hue, theme_dark),
        2 => draw_jellyfish_all(flock, grid, tuning, cw, ch, hue_on, hue),
        4 => draw_frogs_all(flock, grid, tuning, hue_on, hue),
        6 => draw_crabs_all(flock, grid, tuning, cw, ch, hue_on, hue),
        7 => draw_turtles_all(flock, grid, tuning, cw, ch, hue_on, hue, theme_dark),
        _ => {}
    }
}

pub fn tap_swimmers(flock: &mut FlockState, tuning: &TuningParams, x: f32, y: f32) -> bool {
    match flock.species {
        1 => {
            // Koi food pellets
            let n = 7 + (flock.rand01() * 5.0).floor() as usize;
            let now = flock.time;
            for _ in 0..n {
                let ang = flock.rand_range(0.0, TAU);
                let r = 70.0 * flock.rand01().sqrt();
                let hx = x + ang.cos() * r;
                let hy = y + ang.sin() * r;
                let pellet = FoodPellet {
                    x: hx,
                    y: hy,
                    vx: ang.cos() * flock.rand_range(4.0, 14.0),
                    vy: ang.sin() * flock.rand_range(4.0, 14.0),
                    born: now,
                };
                if flock.food_len >= KOI_FOOD_MAX {
                    // Drop oldest to maintain max 60 pellets
                    for k in 1..KOI_FOOD_MAX {
                        flock.foods[k - 1] = flock.foods[k];
                    }
                    flock.foods[KOI_FOOD_MAX - 1] = pellet;
                } else {
                    let pos = flock.food_len;
                    flock.foods[pos] = pellet;
                    flock.food_len += 1;
                }
                flock.events.push(StampEvent {
                    x: hx,
                    y: hy,
                    radius: 1,
                    amount: 0.5,
                });
            }
            true
        }
        7 => {
            // Turtle water ripple + startle
            flock.push_ripple(x, y, 2.2, 260.0);
            let n = flock.id.len();
            for i in 0..n {
                let dx = flock.x[i] - x;
                let dy = flock.y[i] - y;
                let dist_raw = (dx * dx + dy * dy).sqrt();
                let dist = if dist_raw > 0.0 { dist_raw } else { 1.0 };
                if dist > STARTLE_RADIUS {
                    continue;
                }
                let r = 1.0 - dist / STARTLE_RADIUS;
                startle_swimmers(flock, i, dx / dist, dy / dist, r, tuning);
            }
            true
        }
        _ => false,
    }
}

pub fn startle_swimmers(
    flock: &mut FlockState,
    idx: usize,
    dx: f32,
    dy: f32,
    r: f32,
    tuning: &TuningParams,
) {
    match flock.species {
        2 => {
            flock.phase[idx] = (flock.phase[idx] / TAU).floor() * TAU + TAU;
            let a = 260.0 * r * flock.depth[idx];
            let h = flock.heading[idx];
            flock.vx[idx] += h.cos() * a;
            flock.vy[idx] += h.sin() * a;
            flock.startled_until[idx] = flock.time + 0.8;
        }
        4 => {
            if flock.mode[idx] == 0 {
                frog_start_leap(flock, idx, tuning, dy.atan2(dx), 1.0 + r, false);
                flock.startled_until[idx] = flock.time + flock.fb[idx];
            }
        }
        6 => {
            let scare = tuning.p3;
            if scare <= 0.0 {
                return;
            }
            let flee_dir = dy.atan2(dx) + flock.rand_range(-0.35, 0.35);
            let flee_speed = flock.cruise(tuning, flock.depth[idx]) * (2.5 + 3.0 * r) * scare;
            let now = flock.time;
            let end = now + (1.0 + 1.5 * r) * scare.sqrt();
            flock.fc[idx] = flee_dir;
            flock.fd[idx] = flee_speed;
            flock.fe[idx] = now;
            flock.startled_until[idx] = end;
            flock.vx[idx] = flee_dir.cos() * flee_speed;
            flock.vy[idx] = flee_dir.sin() * flee_speed;
            flock.mode[idx] = 1;
            flock.until[idx] = end + flock.rand_range(0.3, 1.0);
            flock.fb[idx] = 1.0;
        }
        7 => {
            flock.phase[idx] = (flock.phase[idx] / TAU).floor() * TAU + PI * 0.5;
            let a = 240.0 * r * flock.depth[idx];
            let h = flock.heading[idx];
            flock.vx[idx] += h.cos() * a;
            flock.vy[idx] += h.sin() * a;
            flock.startled_until[idx] = flock.time + 1.0;
        }
        _ => {
            // Default generic startle (Koi)
            let h = r * 420.0 * flock.depth[idx];
            flock.vx[idx] += dx * h;
            flock.vy[idx] += dy * h;
            flock.startled_until[idx] = flock.time + flock.rand_range(0.6, 1.2);
        }
    }
}

// =============================================================================
// 1. KOI (species = 1)
// =============================================================================

const KOI_WHITE_DARK: [f32; 3] = [244.0, 240.0, 230.0];
const KOI_WHITE_LIGHT: [f32; 3] = [222.0, 217.0, 206.0];
const KOI_FIN_DARK: [f32; 3] = [236.0, 226.0, 214.0];
const KOI_FIN_LIGHT: [f32; 3] = [206.0, 196.0, 182.0];
const KOI_RED: [f32; 3] = [222.0, 66.0, 40.0];
const KOI_BLACK: [f32; 3] = [34.0, 34.0, 40.0];
const KOI_GOLD: [f32; 3] = [238.0, 182.0, 64.0];
const KOI_ORANGE: [f32; 3] = [236.0, 124.0, 44.0];
const KOI_FOOD_RGB: [f32; 3] = [232.0, 178.0, 104.0];
const KOI_EYE_BG: [f32; 3] = [14.0, 12.0, 16.0];
const KOI_EYE_FG: [f32; 3] = [255.0, 252.0, 246.0];

const GLYPH_FIN: [u16; 2] = [b'-' as u16, b'=' as u16];
const GLYPH_TAIL_TIP: [u16; 2] = [b'/' as u16, b'\\' as u16];
const GLYPH_EQ: [u16; 1] = [b'=' as u16];
const GLYPH_SHOWA_BLK: [u16; 2] = [b'%' as u16, b'#' as u16];

#[inline(always)]
fn koi_width(v: f32) -> f32 {
    if v < 0.12 {
        0.1 * fast_pow_01(fast_sin(v * (PI * 0.5 / 0.12)), 0.6)
    } else if v < 0.35 {
        0.1 + 0.016 * fast_sin((v - 0.12) * (PI * 0.5 / 0.23))
    } else if v < 0.82 {
        0.116 - 0.088 * smoothstep(0.35, 0.82, v)
    } else {
        0.028 + (v - 0.82) * (0.1 / 0.18)
    }
}

#[inline(always)]
fn koi_pattern(v: f32, l: f32, h: f32) -> f32 {
    fast_sin(v * 11.0 + h) * fast_cos(l * 22.0 + h * 1.3)
        + 0.6 * fast_sin(v * 23.0 + l * 15.0 + h * 2.1)
        + 0.35 * fast_sin(v * 5.0 - h * 0.7)
}

fn step_koi(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    // 1. Update food pellets (prepare)
    let damp = (-dt * 0.8).exp();
    let now = flock.time;
    let mut write_idx = 0usize;
    let food_len = flock.food_len.min(flock.foods.len());
    for i in 0..food_len {
        let mut p = flock.foods[i];
        p.vx *= damp;
        p.vy *= damp;
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        if now - p.born <= KOI_FOOD_LIFE {
            flock.foods[write_idx] = p;
            write_idx += 1;
        }
    }
    flock.food_len = write_idx;

    // 2. Separation across all koi
    flock.separate_all(tuning, 0.5);

    let meander = tuning.p0;
    let tail_beat = tuning.p1;
    let food_range = tuning.p2;
    let n = flock.id.len();

    for i in 0..n {
        ensure_koi_nodes(flock, i);

        // Find closest food pellet within foodRange
        let mut best_food: Option<usize> = None;
        let mut best_dist = food_range;
        let cx = flock.x[i];
        let cy = flock.y[i];
        for fi in 0..flock.food_len {
            let f = flock.foods[fi];
            let dx = f.x - cx;
            let dy = f.y - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < best_dist {
                best_dist = dist;
                best_food = Some(fi);
            }
        }
        let ze_prox = if best_food.is_some() && food_range > 0.0 {
            1.0 - best_dist / food_range
        } else {
            0.0
        };
        let o = if best_food.is_some() {
            0.25 + 0.75 * ze_prox
        } else {
            0.0
        };

        let id_f = flock.id[i] as f32;
        let mut r = if let Some(fi) = best_food {
            let f = flock.foods[fi];
            (f.y - cy).atan2(f.x - cx)
        } else {
            flock.heading_at(tuning, flock.bias[i]) + meander * 0.6 * (now * 0.35 + id_f * 1.7).sin()
        };

        let hx = flock.acc_x[i];
        let hy = flock.acc_y[i];
        if hx != 0.0 || hy != 0.0 {
            let g = flock.cruise(tuning, flock.depth[i]);
            r = (r.sin() * g + hy * 0.3).atan2(r.cos() * g + hx * 0.3);
        }

        let turn_lim = lerp(0.9 * tuning.grip, 2.6, o) * dt;
        flock.heading[i] += angle_diff(flock.heading[i], r).clamp(-turn_lim, turn_lim);

        let c = flock.cruise(tuning, flock.depth[i])
            * lerp(0.85 + 0.25 * (now * 0.5 + id_f).sin(), 1.8, o);
        let h_cur = flock.heading[i];
        flock.vx[i] = h_cur.cos() * c;
        flock.vy[i] = h_cur.sin() * c;
        flock.x[i] += flock.vx[i] * dt;
        flock.y[i] += flock.vy[i] * dt;
        flock.phase[i] += dt * (2.0 + c / 25.0) * tail_beat;

        // Spine node follow (14 nodes)
        let span = flock.span[i];
        let seg_len = span / ((KOI_NODES - 1) as f32);
        let base = i * KOI_NODES * 2;
        flock.koi_nodes[base] = flock.x[i];
        flock.koi_nodes[base + 1] = flock.y[i];
        let mut prev_ang = h_cur + PI;
        for g in 1..KOI_NODES {
            let px = flock.koi_nodes[base + g * 2 - 2];
            let py = flock.koi_nodes[base + g * 2 - 1];
            let nx = flock.koi_nodes[base + g * 2];
            let ny = flock.koi_nodes[base + g * 2 + 1];
            let raw = (ny - py).atan2(nx - px);
            let ang = prev_ang + angle_diff(prev_ang, raw).clamp(-0.22, 0.22);
            flock.koi_nodes[base + g * 2] = px + ang.cos() * seg_len;
            flock.koi_nodes[base + g * 2 + 1] = py + ang.sin() * seg_len;
            prev_ang = ang;
        }

        // Eat reached food pellet
        if let Some(fi) = best_food {
            let f = flock.foods[fi];
            let dx = f.x - flock.x[i];
            let dy = f.y - flock.y[i];
            if (dx * dx + dy * dy).sqrt() < span * 0.1 + 6.0 {
                let last = flock.food_len - 1;
                if fi < last {
                    flock.foods[fi] = flock.foods[last];
                }
                flock.food_len = last;
                flock.events.push(StampEvent {
                    x: f.x,
                    y: f.y,
                    radius: 1,
                    amount: 0.7,
                });
            }
        }

        if flock.passed(i, span * 1.3) {
            flock.reenter(i, tuning);
            enter_creature(flock, i, tuning);
        }
    }
}

fn draw_koi_all(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    cw: f32,
    ch: f32,
    hue_on: bool,
    hue: &[f32; 9],
    theme_dark: bool,
) {
    // 1. Draw food pellets
    let now = flock.time;
    for fi in 0..flock.food_len.min(flock.foods.len()) {
        let f = flock.foods[fi];
        let age = (now - f.born) / KOI_FOOD_LIFE;
        let glyph = if age < 0.7 { b'o' as u16 } else { b'.' as u16 };
        let fog = ((age - 0.5) * 1.6).max(0.0).min(0.9);
        grid.draw_dot(f.x, f.y, glyph, KOI_FOOD_RGB, fog, hue_on, hue);
    }

    // 2. Draw each koi
    let white = if theme_dark { KOI_WHITE_DARK } else { KOI_WHITE_LIGHT };
    let fin = if theme_dark { KOI_FIN_DARK } else { KOI_FIN_LIGHT };
    let tb_clamp = tuning.p1.min(1.5);
    let n_creatures = flock.id.len();

    for idx in 0..n_creatures {
        let base = idx * KOI_NODES * 2;
        if flock.koi_nodes.len() < base + KOI_NODES * 2 {
            continue;
        }
        let span = flock.span[idx];
        let phase = flock.phase[idx];
        let heading = flock.heading[idx];
        let depth = flock.depth[idx];
        let id = flock.id[idx];
        let variety = flock.mode[idx];
        let h_pat = (id as f32) * 1.37;

        // Compute swayed spine nodes on stack (zero allocation)
        let mut d = [0.0f32; KOI_NODES * 2];
        let mut u = [0.0f32; KOI_NODES];
        for y in 0..KOI_NODES {
            let f = (y as f32) / ((KOI_NODES - 1) as f32);
            let m = if y > 0 { y - 1 } else { 0 };
            let e_i = if y < KOI_NODES - 1 { y + 1 } else { KOI_NODES - 1 };
            let mut sx = flock.koi_nodes[base + m * 2] - flock.koi_nodes[base + e_i * 2];
            let mut sy = flock.koi_nodes[base + m * 2 + 1] - flock.koi_nodes[base + e_i * 2 + 1];
            let len = (sx * sx + sy * sy).sqrt();
            if len > 0.0 {
                let inv = 1.0 / len;
                sx *= inv;
                sy *= inv;
            }
            let c = span * 0.06 * fast_pow_01(f, 1.6) * fast_sin(phase - f * 4.5) * tb_clamp;
            d[y * 2] = flock.koi_nodes[base + y * 2] - sy * c;
            d[y * 2 + 1] = flock.koi_nodes[base + y * 2 + 1] + sx * c;
            if y > 0 {
                let dx = d[y * 2] - d[y * 2 - 2];
                let dy = d[y * 2 + 1] - d[y * 2 - 1];
                u[y] = u[y - 1] + (dx * dx + dy * dy).sqrt();
            }
        }

        // Precompute segment vectors & world AABBs outside hot probe closure
        let seg_pad = 0.30 * span;
        let mut seg_hx = [0.0f32; KOI_NODES - 1];
        let mut seg_hy = [0.0f32; KOI_NODES - 1];
        let mut seg_inv_z = [0.0f32; KOI_NODES - 1];
        let mut seg_len = [0.0f32; KOI_NODES - 1];
        let mut seg_min_x = [0.0f32; KOI_NODES - 1];
        let mut seg_max_x = [0.0f32; KOI_NODES - 1];
        let mut seg_min_y = [0.0f32; KOI_NODES - 1];
        let mut seg_max_y = [0.0f32; KOI_NODES - 1];
        for seg in 0..(KOI_NODES - 1) {
            let x0 = d[seg * 2];
            let y0 = d[seg * 2 + 1];
            let x1 = d[seg * 2 + 2];
            let y1 = d[seg * 2 + 3];
            let hx = x1 - x0;
            let hy = y1 - y0;
            let z_raw = hx * hx + hy * hy;
            let z = if z_raw > 0.0 { z_raw } else { 1.0 };
            seg_hx[seg] = hx;
            seg_hy[seg] = hy;
            seg_inv_z[seg] = 1.0 / z;
            seg_len[seg] = z.sqrt();
            seg_min_x[seg] = x0.min(x1) - seg_pad;
            seg_max_x[seg] = x0.max(x1) + seg_pad;
            seg_min_y[seg] = y0.min(y1) - seg_pad;
            seg_max_y[seg] = y0.max(y1) + seg_pad;
        }

        let total_len = if u[KOI_NODES - 1] != 0.0 {
            u[KOI_NODES - 1]
        } else {
            1.0
        };
        let inv_total_len = 1.0 / total_len;
        let inv_span = 1.0 / span.max(1e-4);
        let tail_seg = KOI_NODES - 2;
        let seg_inv_len_tail = 1.0 / seg_len[tail_seg].max(1e-6);
        let mid = KOI_NODES / 2;
        let cx = d[mid * 2];
        let cy = d[mid * 2 + 1];

        // Project spine nodes into tight local (u, v) OBB bounds around (cx, cy)
        let cos_h = fast_cos(heading);
        let sin_h = fast_sin(heading);
        let mut u_min = 0.0f32;
        let mut u_max = 0.0f32;
        let mut v_min = 0.0f32;
        let mut v_max = 0.0f32;
        for y in 0..KOI_NODES {
            let dx = d[y * 2] - cx;
            let dy = d[y * 2 + 1] - cy;
            let lu = (dx * cos_h + dy * sin_h) * inv_span;
            let lv = (-dx * sin_h + dy * cos_h) * inv_span;
            u_min = u_min.min(lu);
            u_max = u_max.max(lu);
            v_min = v_min.min(lv);
            v_max = v_max.max(lv);
        }
        u_min -= 0.28;
        u_max += 0.28;
        v_min -= 0.28;
        v_max += 0.28;

        let fin_wave = 0.8 + 0.2 * fast_sin(phase * 0.7);
        let fog = GardenGrid::fog_for(depth, tuning.fog);

        grid.shape_creature_bounds(
            cx,
            cy,
            span,
            heading,
            id,
            0.72,
            u_min,
            u_max,
            v_min,
            v_max,
            1.0,
            0.0,
            fog,
            now,
            tuning.shimmer,
            tuning.sparkle,
            hue_on,
            hue,
            |_u, _v, wx, wy, ink: &mut InkSample| {
                let mut min_d2 = f32::INFINITY;
                let mut v_spine = 0.0f32;
                let mut best_sign = 1.0f32;
                let mut c_past = 0.0f32;

                for seg in 0..tail_seg {
                    if wx < seg_min_x[seg]
                        || wx > seg_max_x[seg]
                        || wy < seg_min_y[seg]
                        || wy > seg_max_y[seg]
                    {
                        continue;
                    }
                    let tx = d[seg * 2];
                    let ty = d[seg * 2 + 1];
                    let hx = seg_hx[seg];
                    let hy = seg_hy[seg];
                    let rx = wx - tx;
                    let ry = wy - ty;
                    let q_proj = (rx * hx + ry * hy) * seg_inv_z[seg];
                    let at = q_proj.clamp(0.0, 1.0);
                    let dx = rx - hx * at;
                    let dy = ry - hy * at;
                    let d2 = dx * dx + dy * dy;
                    if d2 < min_d2 {
                        min_d2 = d2;
                        v_spine = (u[seg] + at * seg_len[seg]) * inv_total_len;
                        let cross = hx * ry - hy * rx;
                        best_sign = if cross >= 0.0 { 1.0 } else { -1.0 };
                    }
                }

                if wx >= seg_min_x[tail_seg]
                    && wx <= seg_max_x[tail_seg]
                    && wy >= seg_min_y[tail_seg]
                    && wy <= seg_max_y[tail_seg]
                {
                    let tx = d[tail_seg * 2];
                    let ty = d[tail_seg * 2 + 1];
                    let hx = seg_hx[tail_seg];
                    let hy = seg_hy[tail_seg];
                    let rx = wx - tx;
                    let ry = wy - ty;
                    let q_proj = (rx * hx + ry * hy) * seg_inv_z[tail_seg];
                    let cross = hx * ry - hy * rx;
                    if q_proj > 1.0 {
                        let ot = cross.abs() * seg_inv_len_tail;
                        let ot2 = ot * ot;
                        if ot2 < min_d2 {
                            min_d2 = ot2;
                            v_spine = 1.0;
                            c_past = (q_proj - 1.0) * seg_len[tail_seg] * inv_span;
                            best_sign = if cross >= 0.0 { 1.0 } else { -1.0 };
                        }
                    } else {
                        let at = q_proj.max(0.0);
                        let dx = rx - hx * at;
                        let dy = ry - hy * at;
                        let d2 = dx * dx + dy * dy;
                        if d2 < min_d2 {
                            min_d2 = d2;
                            v_spine = (u[tail_seg] + at * seg_len[tail_seg]) * inv_total_len;
                            best_sign = if cross >= 0.0 { 1.0 } else { -1.0 };
                            c_past = 0.0;
                        }
                    }
                }

                if min_d2 == f32::INFINITY {
                    return false;
                }
                if c_past > 0.0 {
                    ink.au = v_spine;
                    return false;
                }

                let d_abs = min_d2.sqrt() * inv_span;
                let l_side = d_abs * best_sign;
                ink.au = v_spine;
                ink.av = l_side;

                let n_w = koi_width(v_spine);

                if d_abs > n_w {
                    let pec = v_spine > 0.17
                        && v_spine < 0.34
                        && d_abs < n_w + 0.1 * fin_wave * fast_sin((v_spine - 0.17) * (PI / 0.17));
                    let pel = v_spine > 0.48
                        && v_spine < 0.6
                        && d_abs < n_w + 0.05 * fast_sin((v_spine - 0.48) * (PI / 0.12));
                    if pec || pel {
                        return ink.set(fin[0], fin[1], fin[2], INK_SHELL, &GLYPH_FIN);
                    }
                    return false;
                }

                if v_spine > 0.82 {
                    if v_spine > 0.93 && d_abs < (v_spine - 0.93) * (0.06 / 0.07) {
                        return false;
                    }
                    let g_slice: &'static [u16] = if v_spine > 0.9 {
                        &GLYPH_TAIL_TIP
                    } else {
                        &GLYPH_EQ
                    };
                    return ink.set(fin[0], fin[1], fin[2], INK_SHELL, g_slice);
                }

                let pat = koi_pattern(v_spine, l_side, h_pat) > 0.25;

                match variety {
                    0 => {
                        // kohaku
                        if pat && v_spine < 0.8 {
                            ink.set(KOI_RED[0], KOI_RED[1], KOI_RED[2], INK_PLAIN, &[])
                        } else {
                            ink.set(white[0], white[1], white[2], INK_PLAIN, &[])
                        }
                    }
                    1 => {
                        // sanke
                        if fast_hash(
                            (v_spine * 30.0).round() as i32,
                            (l_side * 60.0).round() as i32,
                            id,
                        ) > 0.9
                            && v_spine > 0.15
                        {
                            ink.set(KOI_BLACK[0], KOI_BLACK[1], KOI_BLACK[2], INK_RIM, &[])
                        } else if pat && v_spine < 0.8 {
                            ink.set(KOI_RED[0], KOI_RED[1], KOI_RED[2], INK_PLAIN, &[])
                        } else {
                            ink.set(white[0], white[1], white[2], INK_PLAIN, &[])
                        }
                    }
                    2 => {
                        // showa
                        if koi_pattern(v_spine, l_side, h_pat + 4.0) > 0.55 {
                            ink.set(white[0], white[1], white[2], INK_PLAIN, &[])
                        } else if pat {
                            ink.set(KOI_RED[0], KOI_RED[1], KOI_RED[2], INK_PLAIN, &[])
                        } else {
                            ink.set(
                                KOI_BLACK[0],
                                KOI_BLACK[1],
                                KOI_BLACK[2],
                                INK_RIM,
                                &GLYPH_SHOWA_BLK,
                            )
                        }
                    }
                    3 => {
                        // ogon
                        ink.set(KOI_GOLD[0], KOI_GOLD[1], KOI_GOLD[2], INK_SHIMMER, &[])
                    }
                    _ => {
                        // chagoi
                        let u_rat = d_abs / n_w;
                        let shade = 1.0 - 0.15 * u_rat;
                        ink.set(
                            KOI_ORANGE[0] * shade,
                            KOI_ORANGE[1] * shade,
                            KOI_ORANGE[2],
                            INK_SHIMMER,
                            &[],
                        )
                    }
                }
            },
        );

        // Eyes
        let m_eye = koi_width(0.09) * 0.55 * span;
        if 2.0 * m_eye >= cw {
            let y_arc = 0.09 * total_len;
            let mut f = 0usize;
            while f < KOI_NODES - 2 && u[f + 1] < y_arc {
                f += 1;
            }
            let du = u[f + 1] - u[f];
            let m = if du != 0.0 { du } else { 1.0 };
            let e_t = (y_arc - u[f]) / m;
            let tx = (d[f * 2 + 2] - d[f * 2]) / m;
            let ty = (d[f * 2 + 3] - d[f * 2 + 1]) / m;
            let lx = d[f * 2] + tx * e_t * m;
            let ly = d[f * 2 + 1] + ty * e_t * m;
            for side in [-1.0f32, 1.0] {
                grid.draw_spot(
                    lx - ty * m_eye * side,
                    ly + tx * m_eye * side,
                    0x25CF,
                    KOI_EYE_FG,
                    KOI_EYE_BG,
                    fog,
                    hue_on,
                    hue,
                );
            }
        }

        // Trail shed from tail
        grid.shed_at(
            d[(KOI_NODES - 2) * 2],
            d[(KOI_NODES - 2) * 2 + 1],
            0.02 * depth,
            cw,
            ch,
            tuning.trail,
        );
    }
}

// =============================================================================
// 2. JELLYFISH (species = 2)
// =============================================================================

const JELLY_LN: [f32; 3] = [255.0, 168.0, 230.0];
const JELLY_FN: [f32; 3] = [232.0, 56.0, 182.0];
const JELLY_QT: [f32; 3] = [255.0, 200.0, 240.0];
const JELLY_TN: [f32; 3] = [255.0, 214.0, 244.0];
const JELLY_HN: [f32; 3] = [255.0, 240.0, 250.0];
const JELLY_PN: [f32; 3] = [255.0, 214.0, 240.0];
const JELLY_ON: [f32; 3] = [204.0, 56.0, 172.0];
const JELLY_RN: [f32; 3] = [232.0, 100.0, 204.0];
const JELLY_CN: [f32; 3] = [255.0, 170.0, 226.0];

const GLYPH_DOT: [u16; 1] = [b'.' as u16];
const GLYPH_O: [u16; 1] = [b'o' as u16];
const GLYPH_PIPE: [u16; 1] = [b'|' as u16];
const GLYPH_RIM_JELLY: [u16; 2] = [b':' as u16, b';' as u16];
const GLYPH_SPOT_JELLY: [u16; 2] = [b'.' as u16, b'\'' as u16];
const GLYPH_BODY_JELLY: [u16; 2] = [b' ' as u16, b'.' as u16];
const GLYPH_FRILLS: [u16; 4] = [b'{' as u16, b'}' as u16, b'~' as u16, 0x00A7]; // {}~§

#[inline(always)]
fn jelly_pulse_glow(phase: f32) -> f32 {
    let e = fract(phase / TAU);
    if e < 0.16 {
        smoothstep(0.0, 0.16, e)
    } else {
        (-(e - 0.16) * 4.5).exp()
    }
}

fn step_jellyfish(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    flock.separate_all(tuning, 0.5);

    let pulse_rate = tuning.p0;
    let pulse_power = tuning.p1;
    let inv_dt = if dt > 1e-6 { 1.0 / dt } else { 0.0 };
    let turn_blend = (dt * 3.0).min(1.0);
    let max_turn = 0.6 * tuning.grip * dt;
    let n = flock.id.len();

    for i in 0..n {
        flock.phase[i] += dt * TAU * 0.6 * pulse_rate * (0.9 + 0.2 * flock.roll[i]);
        let cyc = fract(flock.phase[i] / TAU);
        flock.open_amt[i] = if cyc < 0.22 {
            smoothstep(0.0, 0.22, cyc)
        } else {
            1.0 - smoothstep(0.22, 1.0, cyc)
        };

        let target_h = flock.heading_at(tuning, flock.bias[i]);
        let old_h = flock.heading[i];
        let new_h = old_h + angle_diff(old_h, target_h).clamp(-max_turn, max_turn);
        flock.heading[i] = new_h;
        flock.fa[i] += (angle_diff(old_h, new_h) * inv_dt - flock.fa[i]) * turn_blend;

        let r = flock.cruise(tuning, flock.depth[i]);
        let surge = if cyc < 0.22 { 6.2 * r * pulse_power } else { 0.0 };
        let ax = new_h.cos() * surge - flock.vx[i] * 1.4 + flock.acc_x[i];
        let ay = new_h.sin() * surge - flock.vy[i] * 1.4 + flock.acc_y[i];

        flock.move_creature(i, dt, r * 3.0, ax, ay);
        let pad = flock.span[i] * 1.4;
        if flock.passed(i, pad) {
            flock.reenter(i, tuning);
        }
    }
}

fn draw_jellyfish_all(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    cw: f32,
    ch: f32,
    hue_on: bool,
    hue: &[f32; 9],
) {
    // 1. Marine snow background particles
    let w = flock.width;
    let h = flock.height;
    let t = flock.time;
    if w > 0.0 && h > 0.0 {
        let snow_n = ((w * h) / 6000.0).round() as i32;
        for o in 0..snow_n {
            let r = 3.0 + 9.0 * fast_hash(o, 3, 1);
            let sx = fast_hash(o, 1, 1) * w + fast_sin(t * 0.25 + (o as f32)) * 6.0;
            let sy = (fast_hash(o, 2, 1) * h - t * r).rem_euclid(h);
            let c = 0.5 + 0.5 * fast_sin(t * (0.8 + 1.6 * fast_hash(o, 4, 1)) + (o as f32));
            let d = fast_hash(o, 5, 1) > 0.92;
            let fog = (0.35 + 0.5 * (1.0 - c) + if d { 0.0 } else { 0.15 }).min(0.95);
            grid.draw_dot(
                sx,
                sy,
                if d { b'*' as u16 } else { b'.' as u16 },
                JELLY_CN,
                fog,
                hue_on,
                hue,
            );
        }
    }

    // 2. Each jellyfish
    let pulse_glow = tuning.p2;
    let tentacles = tuning.p3;
    let n_creatures = flock.id.len();

    for idx in 0..n_creatures {
        let cx = flock.x[idx];
        let cy = flock.y[idx];
        let span = flock.span[idx];
        let heading = flock.heading[idx];
        let depth = flock.depth[idx];
        let id = flock.id[idx];
        let phase = flock.phase[idx];
        let squeeze = flock.open_amt[idx];
        let turn = flock.fa[idx];

        let l_fog = GardenGrid::fog_for(depth, tuning.fog);
        let c_bell = 0.32 * (1.0 + 0.14 * squeeze);
        let d_bell = 0.3 * (1.0 - 0.2 * squeeze);
        let u_off = -0.04f32;
        let b_bend = (-turn * 0.5).clamp(-0.5, 0.5);
        let g = jelly_pulse_glow(phase) * pulse_glow;

        // 8 thin outer tentacles
        for m in 0..8usize {
            let y0 = ((m as f32) / 7.0 - 0.5) * 2.0 * d_bell * 0.6;
            let mut f_u = u_off - 0.02;
            let mut f_v = y0;
            let x_len = 1.5 * tentacles * (0.75 + 0.35 * fast_hash(id, m as i32, 4));
            for v_step in 1..=14usize {
                let l_prog = (v_step as f32) / 14.0;
                let cu = u_off - 0.02 - l_prog * x_len * (1.0 - 0.12 * squeeze);
                let cv = y0 * (1.0 - 0.3 * l_prog)
                    + 0.04 * fast_sin(phase - l_prog * 3.5 + (m as f32) * 1.3) * l_prog
                    + b_bend * l_prog * l_prog * 0.4;
                let (wx0, wy0) = FlockState::to_world(cx, cy, heading, span, f_u, f_v);
                let (wx1, wy1) = FlockState::to_world(cx, cy, heading, span, cu, cv);
                let seg_fog = (l_fog + 0.45 + 0.35 * l_prog).min(0.95);
                grid.draw_line(wx0, wy0, wx1, wy1, JELLY_RN, seg_fog, 0, hue_on, hue);
                f_u = cu;
                f_v = cv;
            }
        }

        // 4 frilly oral arms
        for m in 0..4usize {
            let y0 = ((m as f32) / 3.0 - 0.5) * 0.11;
            let x_len = 1.05 * tentacles * (0.8 + 0.3 * fast_hash(id, m as i32, 7));
            for e_step in 1..=26usize {
                let x_prog = (e_step as f32) / 26.0;
                let bu = u_off - x_prog * x_len;
                let bv = y0 * (1.0 - 0.4 * x_prog)
                    + 0.05 * fast_sin(phase * 0.9 - x_prog * 4.5 + (m as f32) * 1.7) * x_prog
                    + b_bend * x_prog * 0.25;
                let frill = 0.055 * (1.0 - 0.5 * x_prog) * fast_cos(x_prog * 9.0 + (m as f32) * 1.3 + t * 0.6);
                let arm_fog = (l_fog + 0.3 * x_prog).min(0.95);

                let (wx, wy) = FlockState::to_world(cx, cy, heading, span, bu, bv);
                let stem_ch = if e_step % 3 != 0 { b':' as u16 } else { b'|' as u16 };
                grid.draw_dot(wx, wy, stem_ch, JELLY_ON, (arm_fog + 0.15).min(0.95), hue_on, hue);

                for side in [-1.0f32, 1.0] {
                    let (fx, fy) = FlockState::to_world(cx, cy, heading, span, bu, bv + frill * side);
                    let gi = (e_step + m + if side > 0.0 { 1 } else { 0 }) % 4;
                    grid.draw_dot(fx, fy, GLYPH_FRILLS[gi], JELLY_PN, arm_fog, hue_on, hue);
                }
            }
            let (sx, sy) = FlockState::to_world(cx, cy, heading, span, u_off - x_len, y0);
            grid.shed_at(sx, sy, 0.015 * depth, cw, ch, tuning.trail);
        }

        // Glow halo around bell
        let k_glow = 1.3 * (1.0 + 0.18 * g);
        let glow_fog = (l_fog + 0.55 - 0.3 * g).clamp(0.0, 0.95);
        let inv_ck = 1.0 / (c_bell * k_glow);
        let inv_dk = 1.0 / (d_bell * k_glow);
        let glow_u_min = (u_off - 0.10).max(u_off - 0.35 * k_glow);
        let glow_u_max = u_off + (c_bell * k_glow + 0.02).max(0.35 * k_glow);
        let glow_v_max = (d_bell * k_glow + 0.02).max(0.35 * k_glow);
        grid.shape_creature_bounds(
            cx,
            cy,
            span,
            heading,
            id,
            0.32 * k_glow + 0.1,
            glow_u_min,
            glow_u_max,
            -glow_v_max,
            glow_v_max,
            1.0,
            0.0,
            glow_fog,
            t,
            tuning.shimmer,
            tuning.sparkle,
            hue_on,
            hue,
            |mu, mv, _wx, _wy, ink: &mut InkSample| {
                let rx = (mu - u_off) * inv_ck;
                let ry = mv * inv_dk;
                if rx * rx + ry * ry < 1.0 && mu > u_off - 0.08 {
                    ink.set(JELLY_QT[0], JELLY_QT[1], JELLY_QT[2], INK_TINT, &GLYPH_DOT)
                } else {
                    false
                }
            },
        );

        // Main bell body
        let inv_c = 1.0 / c_bell;
        let inv_d = 1.0 / d_bell;
        let bell_light = (0.92 + 0.18 * squeeze) * (1.0 + 0.6 * g);
        grid.shape_creature_bounds(
            cx,
            cy,
            span,
            heading,
            id,
            0.42,
            u_off - 0.12,
            u_off + c_bell + 0.05,
            -d_bell - 0.05,
            d_bell + 0.05,
            bell_light,
            0.0,
            l_fog,
            t,
            tuning.shimmer,
            tuning.sparkle,
            hue_on,
            hue,
            |mu, mv, _wx, _wy, ink: &mut InkSample| {
                let f = (mu - u_off) * inv_c;
                let m = mv * inv_d;
                let e2 = f * f + m * m;
                let x_edge = u_off - 0.04 * m * m;
                if e2 > 1.0 || mu < x_edge {
                    if m.abs() > 1.0 || mu > x_edge || mu < x_edge - 0.04 {
                        return false;
                    }
                    let n_sc = 0.04 * fast_sin(fract((m + 1.0) * 5.5) * PI);
                    return mu > x_edge - n_sc
                        && ink.set(JELLY_TN[0], JELLY_TN[1], JELLY_TN[2], INK_GLOW, &GLYPH_O);
                }
                if e2 > 0.7744 {
                    return ink.set(
                        JELLY_QT[0],
                        JELLY_QT[1],
                        JELLY_QT[2],
                        INK_GLOW,
                        &GLYPH_RIM_JELLY,
                    );
                }
                if f > 0.3 {
                    let nx = (f * 11.0).round();
                    let ny = (m * 13.0).round();
                    let dx = f * 11.0 - nx;
                    let dy = m * 13.0 - ny;
                    if dx * dx + dy * dy < 0.1024
                        && fast_hash(nx as i32, ny as i32, id) > 0.45
                    {
                        return ink.set(
                            JELLY_HN[0],
                            JELLY_HN[1],
                            JELLY_HN[2],
                            INK_GLOW,
                            &GLYPH_SPOT_JELLY,
                        );
                    }
                }
                if e2 > 0.1225 {
                    let l_ang = fast_atan2(m, f);
                    if fract(l_ang * (6.0 / PI)) < 0.1 {
                        return ink.set(
                            JELLY_QT[0],
                            JELLY_QT[1],
                            JELLY_QT[2],
                            INK_GLOW,
                            &GLYPH_PIPE,
                        );
                    }
                }
                let f_c = f.clamp(0.0, 1.0);
                let c_bright = 0.75 + 0.25 * f_c.max(e2);
                let mix = f_c * 0.8;
                let dr = lerp(JELLY_FN[0], JELLY_LN[0], mix) * c_bright;
                let dg = lerp(JELLY_FN[1], JELLY_LN[1], mix) * c_bright;
                let db = lerp(JELLY_FN[2], JELLY_LN[2], mix) * c_bright;
                ink.set(dr, dg, db, INK_GLOW, &GLYPH_BODY_JELLY)
            },
        );
    }
}

// =============================================================================
// 4. FROGS (species = 4) — #1 hotspot in JS (460ms/frame) -> zero-alloc Rust
// =============================================================================

const FROG_UT: [f32; 3] = [104.0, 184.0, 76.0];
const FROG_CN: [f32; 3] = [92.0, 164.0, 66.0];
const FROG_DN: [f32; 3] = [30.0, 70.0, 30.0];
const FROG_UN: [f32; 3] = [190.0, 222.0, 130.0];
const FROG_PN: [f32; 3] = [206.0, 226.0, 150.0];
const FROG_GN: [f32; 3] = [36.0, 80.0, 32.0];
const FROG_MN: [f32; 3] = [240.0, 240.0, 228.0];
const FROG_FN: [f32; 3] = [16.0, 16.0, 12.0];
const FROG_YN: [f32; 3] = [20.0, 30.0, 16.0];
const FROG_FE: [f32; 3] = [120.0, 190.0, 90.0];

const FROG_HIND_REST: [[f32; 2]; 4] = [[-0.16, 0.11], [0.0, 0.22], [-0.19, 0.25], [-0.04, 0.31]];
const FROG_HIND_LEAP: [[f32; 2]; 4] = [[-0.17, 0.09], [-0.38, 0.15], [-0.56, 0.13], [-0.68, 0.15]];
const FROG_HIND_RAD: [f32; 3] = [0.056, 0.04, 0.026];

const FROG_FRONT_REST: [[f32; 2]; 3] = [[0.06, 0.1], [0.09, 0.19], [0.18, 0.2]];
const FROG_FRONT_MID: [[f32; 2]; 3] = [[0.06, 0.1], [0.02, 0.16], [-0.06, 0.15]];
const FROG_FRONT_LAND: [[f32; 2]; 3] = [[0.08, 0.11], [0.16, 0.19], [0.27, 0.19]];
const FROG_FRONT_RAD: [f32; 2] = [0.028, 0.022];

const FROG_LEAP_SCALES: [f32; 5] = [1.0, 0.8, 1.2, 0.65, 1.35];

#[inline(always)]
fn frog_body_width(t: f32, e: f32) -> f32 {
    let t1 = (t + 0.1) * (1.0 / 0.18);
    let s = 0.155 * (1.0 - t1 * t1).max(0.0).sqrt();
    let t2 = (t - 0.12) * (1.0 / 0.18);
    let mut i = 0.15 * e * (1.0 - t2 * t2).max(0.0).sqrt();
    if t > 0.18 {
        let t3 = (t - 0.18) * (1.0 / 0.12);
        i *= 1.0 - 0.5 * t3 * t3;
    }
    s.max(i)
}

#[derive(Clone, Copy)]
struct FrogLegSegs<const M: usize> {
    ax: [f32; M],
    ay: [f32; M],
    ox: [f32; M],
    oy: [f32; M],
    inv_l2: [f32; M],
    rads: [f32; M],
    inv_m: f32,
}

#[inline(always)]
fn precompute_frog_legs<const N: usize, const M: usize>(
    pts: &[[f32; 2]; N],
    rads: &[f32; M],
) -> FrogLegSegs<M> {
    let mut ax = [0.0f32; M];
    let mut ay = [0.0f32; M];
    let mut ox = [0.0f32; M];
    let mut oy = [0.0f32; M];
    let mut inv_l2 = [0.0f32; M];
    for seg in 0..M {
        let px = pts[seg][0];
        let py = pts[seg][1];
        let dx = pts[seg + 1][0] - px;
        let dy = pts[seg + 1][1] - py;
        let l2 = dx * dx + dy * dy;
        ax[seg] = px;
        ay[seg] = py;
        ox[seg] = dx;
        oy[seg] = dy;
        inv_l2[seg] = if l2 > 0.0 { 1.0 / l2 } else { 1.0 };
    }
    FrogLegSegs {
        ax,
        ay,
        ox,
        oy,
        inv_l2,
        rads: *rads,
        inv_m: 1.0 / (M as f32),
    }
}

#[inline(always)]
fn frog_leg_hit_precomp<const M: usize>(segs: &FrogLegSegs<M>, u: f32, k: f32) -> Option<f32> {
    for seg in 0..M {
        let (d2, h) = dist_seg_t_sq_precomp(
            u,
            k,
            segs.ax[seg],
            segs.ay[seg],
            segs.ox[seg],
            segs.oy[seg],
            segs.inv_l2[seg],
        );
        let rad = segs.rads[seg] * (1.0 - 0.25 * h);
        if d2 <= rad * rad {
            return Some((seg as f32 + h) * segs.inv_m);
        }
    }
    None
}

fn frog_start_leap(
    flock: &mut FlockState,
    idx: usize,
    tuning: &TuningParams,
    target_s: f32,
    power_mult: f32,
    check_sep: bool,
) {
    let f_head = flock.heading_at(tuning, 0.0);
    let s = if check_sep {
        f_head + angle_diff(f_head, target_s).clamp(-0.35, 0.35)
    } else {
        target_s
    };
    let o = s.cos();
    let r = s.sin();
    let leap_p = tuning.p1;
    let h = flock.span[idx] * flock.rand_range(2.4, 3.6) * leap_p * tuning.speed * power_mult;
    let mut l = h;

    if check_sep && tuning.separation > 0.0 {
        let mut best_clear = -1.0f32;
        let n = flock.id.len();
        let my_depth = flock.depth[idx];
        let my_span = flock.span[idx];
        let my_x = flock.x[idx];
        let my_y = flock.y[idx];
        let threshold = 0.6 * (tuning.separation / 300.0);

        for &d in &FROG_LEAP_SCALES {
            let ux = my_x + o * h * d;
            let uy = my_y + r * h * d;
            let mut g = f32::INFINITY;
            for p in 0..n {
                if p == idx || (flock.depth[p] - my_depth).abs() > 0.2 {
                    continue;
                }
                let (kx, ky) = if flock.mode[p] != 0 {
                    (flock.fe[p], flock.ff[p])
                } else {
                    (flock.x[p], flock.y[p])
                };
                let dx = ux - kx;
                let dy = uy - ky;
                let dist = (dx * dx + dy * dy).sqrt() / (my_span + flock.span[p]);
                if dist < g {
                    g = dist;
                }
            }
            if g > best_clear {
                best_clear = g;
                l = h * d;
            }
            if g >= threshold {
                break;
            }
        }
    }

    let dur = flock.rand_range(0.42, 0.55)
        * leap_p.max(0.0).sqrt()
        * if power_mult > 1.0 { 0.8 } else { 1.0 };
    let from_x = flock.x[idx];
    let from_y = flock.y[idx];
    let to_x = from_x + o * l;
    let to_y = from_y + r * l;

    flock.mode[idx] = 1;
    flock.fa[idx] = 0.0;
    flock.fb[idx] = dur;
    flock.heading[idx] = s;
    flock.fc[idx] = from_x;
    flock.fd[idx] = from_y;
    flock.fe[idx] = to_x;
    flock.ff[idx] = to_y;
    flock.vx[idx] = (to_x - from_x) / dur;
    flock.vy[idx] = (to_y - from_y) / dur;
}

fn step_frogs(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    let now = flock.time;
    let hop = tuning.p0;
    let n = flock.id.len();

    for i in 0..n {
        if flock.mode[i] == 0 {
            flock.vx[i] = 0.0;
            flock.vy[i] = 0.0;
            let aim = flock.phase[i];
            flock.face_creature(i, dt, 2.5, aim);
            if now >= flock.until[i] {
                frog_start_leap(flock, i, tuning, aim, 1.0, true);
            }
            continue;
        }

        let dur = flock.fb[i].max(1e-4);
        flock.fa[i] += dt / dur;
        let s = flock.fa[i];
        if s >= 1.0 {
            let to_x = flock.fe[i];
            let to_y = flock.ff[i];
            flock.mode[i] = 0;
            flock.x[i] = to_x;
            flock.y[i] = to_y;
            flock.vx[i] = 0.0;
            flock.vy[i] = 0.0;
            flock.until[i] = now + flock.rand_range(0.5, 2.2) / (hop * tuning.speed);
            let aim_bias = flock.bias[i] + flock.rand_range(-0.7, 0.7);
            flock.phase[i] = flock.heading_at(tuning, aim_bias);
            flock.events.push(StampEvent {
                x: to_x,
                y: to_y,
                radius: 2,
                amount: 0.7 * flock.depth[i] * tuning.trail,
            });
            let pad = flock.span[i];
            if flock.passed(i, pad) {
                flock.reenter(i, tuning);
                enter_creature(flock, i, tuning);
            }
            continue;
        }

        flock.x[i] = lerp(flock.fc[i], flock.fe[i], s);
        flock.y[i] = lerp(flock.fd[i], flock.ff[i], s);
    }
}

fn draw_frogs_all(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    hue_on: bool,
    hue: &[f32; 9],
) {
    let t = flock.time;
    let height_param = tuning.p2;
    let n_creatures = flock.id.len();

    for idx in 0..n_creatures {
        let leaping = flock.mode[idx] != 0;
        let n = if leaping { flock.fa[idx] } else { 0.0 };
        let a = 4.0 * n * (1.0 - n) * height_param;
        let span = flock.span[idx] * (1.0 + 0.35 * a);
        let cx = flock.x[idx];
        let cy = flock.y[idx];
        let heading = flock.heading[idx];
        let depth = flock.depth[idx];
        let id = flock.id[idx];
        let fog = GardenGrid::fog_for(depth, tuning.fog);

        let l = if leaping {
            smoothstep(0.0, 0.16, n) * (1.0 - smoothstep(0.72, 1.0, n))
        } else {
            0.0
        };

        let mut c_pts = [[0.0f32; 2]; 4];
        for j in 0..4 {
            c_pts[j][0] = lerp(FROG_HIND_REST[j][0], FROG_HIND_LEAP[j][0], l);
            c_pts[j][1] = lerp(FROG_HIND_REST[j][1], FROG_HIND_LEAP[j][1], l);
        }

        let mut d_pts = [[0.0f32; 2]; 3];
        if leaping {
            if n < 0.6 {
                let s = smoothstep(0.0, 0.2, n);
                for j in 0..3 {
                    d_pts[j][0] = lerp(FROG_FRONT_REST[j][0], FROG_FRONT_MID[j][0], s);
                    d_pts[j][1] = lerp(FROG_FRONT_REST[j][1], FROG_FRONT_MID[j][1], s);
                }
            } else {
                let s = smoothstep(0.6, 0.95, n);
                for j in 0..3 {
                    d_pts[j][0] = lerp(FROG_FRONT_MID[j][0], FROG_FRONT_LAND[j][0], s);
                    d_pts[j][1] = lerp(FROG_FRONT_MID[j][1], FROG_FRONT_LAND[j][1], s);
                }
            }
        } else {
            d_pts = FROG_FRONT_REST;
        }

        let u_breath = if leaping {
            1.0
        } else {
            1.0 + 0.045 * fast_sin(t * 6.0 + (id as f32))
        };
        let blinking = !leaping && fract(t * 0.21 + (id as f32) * 0.37) < 0.035;

        // Webbed toes
        let hind_ang = fast_atan2(c_pts[3][1] - c_pts[2][1], c_pts[3][0] - c_pts[2][0]);
        let front_ang = fast_atan2(d_pts[2][1] - d_pts[1][1], d_pts[2][0] - d_pts[1][0]);
        for side in [-1.0f32, 1.0] {
            for x in 0..4usize {
                let v = hind_ang + ((x as f32) / 3.0 - 0.5) * 1.2;
                grid.draw_line_body(
                    cx,
                    cy,
                    heading,
                    span,
                    c_pts[3][0],
                    c_pts[3][1] * side,
                    c_pts[3][0] + fast_cos(v) * 0.075,
                    (c_pts[3][1] + fast_sin(v) * 0.075) * side,
                    FROG_FE,
                    fog,
                    0,
                    hue_on,
                    hue,
                );
            }
            for x in 0..3usize {
                let v = front_ang + ((x as f32) / 2.0 - 0.5) * 1.1;
                grid.draw_line_body(
                    cx,
                    cy,
                    heading,
                    span,
                    d_pts[2][0],
                    d_pts[2][1] * side,
                    d_pts[2][0] + fast_cos(v) * 0.045,
                    (d_pts[2][1] + fast_sin(v) * 0.045) * side,
                    FROG_FE,
                    fog,
                    0,
                    hue_on,
                    hue,
                );
            }
        }

        // Precompute tight dynamic local bounds & leg segments outside shape_creature_bounds
        let mut u_min = -0.31f32;
        let mut u_max = 0.32f32;
        let mut v_max = 0.24f32;
        for j in 0..4 {
            u_min = u_min.min(c_pts[j][0] - 0.075);
            u_max = u_max.max(c_pts[j][0] + 0.075);
            v_max = v_max.max(c_pts[j][1].abs() + 0.075);
        }
        for j in 0..3 {
            u_min = u_min.min(d_pts[j][0] - 0.075);
            u_max = u_max.max(d_pts[j][0] + 0.075);
            v_max = v_max.max(d_pts[j][1].abs() + 0.075);
        }
        let v_min = -v_max;
        let hind_segs = precompute_frog_legs(&c_pts, &FROG_HIND_RAD);
        let front_segs = precompute_frog_legs(&d_pts, &FROG_FRONT_RAD);

        // Body & legs SDF
        let foot_y = c_pts[3][0];
        let foot_f = c_pts[3][1];
        let foot_ang = fast_atan2(foot_f - c_pts[2][1], foot_y - c_pts[2][0]);

        grid.shape_creature_bounds(
            cx,
            cy,
            span,
            heading,
            id,
            0.9,
            u_min,
            u_max,
            v_min,
            v_max,
            1.0 + 0.15 * a,
            0.0,
            fog,
            t,
            tuning.shimmer,
            tuning.sparkle,
            hue_on,
            hue,
            |g, p, _wx, _wy, ink: &mut InkSample| {
                let k = p.abs();
                if g > -0.29 && g < 0.3 && k <= 0.165 {
                    let m_w = frog_body_width(g, u_breath);
                    if k <= m_w {
                        if (k - 0.11).abs() < 0.012 && g > -0.22 && g < 0.14 {
                            return ink.set(FROG_PN[0], FROG_PN[1], FROG_PN[2], INK_GLOW, &[]);
                        }
                        if g < 0.1 {
                            if spot_noise(g, p, 0.085, 0.024, id) {
                                return ink.set(FROG_DN[0], FROG_DN[1], FROG_DN[2], INK_RIM, &[]);
                            }
                            if spot_noise(g, p, 0.085, 0.036, id) {
                                return ink.set(FROG_UN[0], FROG_UN[1], FROG_UN[2], INK_GLOW, &[]);
                            }
                        }
                        let l_lum = 0.9 + 0.2 * (1.0 - k / m_w.max(0.001));
                        return ink.set(
                            FROG_UT[0] * l_lum,
                            FROG_UT[1] * l_lum,
                            FROG_UT[2] * l_lum,
                            INK_GLOW,
                            &[],
                        );
                    }
                }

                let dfx = g - foot_y;
                let dfy = k - foot_f;
                if dfx * dfx + dfy * dfy < 0.0036 {
                    let mut v = fast_atan2(dfy, dfx) - foot_ang;
                    if v > PI {
                        v -= TAU;
                    } else if v < -PI {
                        v += TAU;
                    }
                    if v.abs() < 0.5 {
                        return ink.set(
                            FROG_FE[0],
                            FROG_FE[1],
                            FROG_FE[2],
                            INK_SHELL,
                            &GLYPH_DOT,
                        );
                    }
                }

                if let Some(leg_t) = frog_leg_hit_precomp(&hind_segs, g, k)
                    .or_else(|| frog_leg_hit_precomp(&front_segs, g, k))
                {
                    if fract(leg_t * 4.5) < 0.3 {
                        ink.set(FROG_GN[0], FROG_GN[1], FROG_GN[2], INK_RIM, &[])
                    } else {
                        ink.set(FROG_CN[0], FROG_CN[1], FROG_CN[2], INK_GLOW, &[])
                    }
                } else {
                    false
                }
            },
        );

        // Eyes
        for side in [-1.0f32, 1.0] {
            let (ex, ey) = FlockState::to_world(cx, cy, heading, span, 0.18, 0.1 * side);
            if blinking {
                grid.draw_spot(ex, ey, b'-' as u16, FROG_YN, FROG_UT, fog, hue_on, hue);
            } else {
                grid.draw_spot(ex, ey, 0x25CF, FROG_FN, FROG_MN, fog, hue_on, hue);
            }
        }
    }
}

// =============================================================================
// 6. CRABS (species = 6)
// =============================================================================

const CRAB_MS: [f32; 3] = [204.0, 82.0, 52.0];
const CRAB_WS: [f32; 3] = [232.0, 132.0, 92.0];
const CRAB_YE: [f32; 3] = [140.0, 46.0, 32.0];
const CRAB_ME: [f32; 3] = [214.0, 92.0, 56.0];
const CRAB_XS: [f32; 3] = [60.0, 30.0, 30.0];
const CRAB_WE: [f32; 3] = [186.0, 72.0, 44.0];
const CRAB_FS: [f32; 3] = [255.0, 252.0, 246.0];
const CRAB_EYE_BG: [f32; 3] = [14.0, 10.0, 10.0];
const CRAB_LEG_BASES: [f32; 4] = [0.07, -0.01, -0.08, -0.14];

const fn const_ln(mut x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut k = 0i32;
    while x > 1.4142135623730951 {
        x *= 0.5;
        k += 1;
    }
    while x < 0.7071067811865476 {
        x *= 2.0;
        k -= 1;
    }
    let y = (x - 1.0) / (x + 1.0);
    let y2 = y * y;
    let mut term = y;
    let mut sum = 0.0;
    let mut n = 1;
    while n <= 23 {
        sum += term / (n as f64);
        term *= y2;
        n += 2;
    }
    2.0 * sum + (k as f64) * std::f64::consts::LN_2
}

const fn const_exp(x: f64) -> f64 {
    let ln2 = std::f64::consts::LN_2;
    let k_f = x / ln2;
    let k = if k_f >= 0.0 {
        (k_f + 0.5) as i32
    } else {
        (k_f - 0.5) as i32
    };
    let r = x - (k as f64) * ln2;
    let mut sum = 1.0;
    let mut term = 1.0;
    let mut n = 1;
    while n <= 18 {
        term *= r / (n as f64);
        sum += term;
        n += 1;
    }
    let mut res = sum;
    let mut i = 0;
    if k > 0 {
        while i < k {
            res *= 2.0;
            i += 1;
        }
    } else if k < 0 {
        while i < -k {
            res *= 0.5;
            i += 1;
        }
    }
    res
}

const fn build_crab_pow_lut(exp: f64) -> [f32; 129] {
    let mut lut = [0.0f32; 129];
    lut[0] = 0.0;
    let mut i = 1usize;
    while i < 128 {
        let x = (i as f64) / 128.0;
        lut[i] = const_exp(exp * const_ln(x)) as f32;
        i += 1;
    }
    lut[128] = 1.0;
    lut
}

const CRAB_POW22_LUT: [f32; 129] = build_crab_pow_lut(2.2);
const CRAB_POW24_LUT: [f32; 129] = build_crab_pow_lut(2.4);

fn step_crabs(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    flock.separate_all(tuning, 0.42);

    let now = flock.time;
    let burst = tuning.p0;
    let rest = tuning.p1;
    let leg_speed = tuning.p2;
    let n = flock.id.len();

    for i in 0..n {
        if now >= flock.until[i] {
            let running = flock.mode[i] == 0 || rest <= 0.0;
            flock.mode[i] = if running { 1 } else { 0 };
            flock.until[i] = now
                + if running {
                    flock.rand_range(0.5, 1.6) * burst
                } else {
                    flock.rand_range(0.3, 1.4) * rest
                };
        }

        let a = flock.cruise(tuning, flock.depth[i]);
        let o = flock.heading_at(tuning, flock.bias[i]);
        let r = now < flock.startled_until[i];
        let flee_dir = flock.fc[i];
        let flee_speed = flock.fd[i];
        let flee_from = flock.fe[i];

        let h = if r {
            let den = flock.startled_until[i] - flee_from;
            if den.abs() > 1e-6 {
                (now - flee_from) / den
            } else {
                1.0
            }
        } else {
            1.0
        };
        let l = if r { flee_dir } else { o };

        let (steer_dir, steer_spd, steer_grip) = if r {
            (flee_dir, a.max(flee_speed * (1.0 - h * h)), 8.0)
        } else {
            let tgt_spd = if flock.mode[i] != 0 { a } else { 0.0 };
            (o, tgt_spd, tuning.grip * 2.0)
        };
        let ax = (steer_dir.cos() * steer_spd - flock.vx[i]) * steer_grip + flock.acc_x[i];
        let ay = (steer_dir.sin() * steer_spd - flock.vy[i]) * steer_grip + flock.acc_y[i];

        let max_spd = if r { (a * 2.0).max(flee_speed) } else { a * 2.0 };
        let c = flock.move_creature(i, dt, max_spd, ax, ay);

        let pad = flock.span[i];
        if flock.passed(i, pad) {
            flock.reenter(i, tuning);
            enter_creature(flock, i, tuning);
        }

        let facing = flock.fa[i];
        let d = if r && angle_diff(flock.heading[i] + facing * (PI * 0.5), l).abs() > PI * 0.5 {
            -facing
        } else {
            facing
        };
        let u = l - d * (PI * 0.5);
        let b = (if r { 10.0 } else { 3.0 }) * dt;
        flock.heading[i] += angle_diff(flock.heading[i], u).clamp(-b, b);
        flock.phase[i] += dt * c * leg_speed / (flock.span[i] * 0.09).max(4.0);
        flock.fb[i] = (flock.fb[i] - dt * 0.7).max(0.0);
    }
}

fn draw_crabs_all(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    cw: f32,
    ch: f32,
    hue_on: bool,
    hue: &[f32; 9],
) {
    let t = flock.time;
    let n_creatures = flock.id.len();
    let cos_f = 0.55f32.cos();
    let sin_f = 0.55f32.sin();

    for idx in 0..n_creatures {
        let cx = flock.x[idx];
        let cy = flock.y[idx];
        let span = flock.span[idx];
        let heading = flock.heading[idx];
        let depth = flock.depth[idx];
        let id = flock.id[idx];
        let gait = flock.phase[idx];
        let alarm = flock.fb[idx];
        let fog = GardenGrid::fog_for(depth, tuning.fog);

        // 8 articulated legs
        for side in [-1.0f32, 1.0] {
            let side_off = if side > 0.0 { PI } else { 0.0 };
            for (c_i, &l_base) in CRAB_LEG_BASES.iter().enumerate() {
                let d_ang = gait + (c_i as f32) * (PI * 0.5) + side_off;
                let sin_d = fast_sin(d_ang);
                let cos_d = fast_cos(d_ang);
                let u_lift = sin_d.max(0.0);
                let b_stride = 0.04 * cos_d;
                let g = (c_i as f32 - 1.5) * 0.06;
                let pu = l_base + g * 0.6;
                let pv = (0.36 - 0.03 * u_lift) * side;
                let mu = l_base + g * 1.4 + b_stride;
                let mv = (0.52 + 0.03 * cos_d - 0.06 * u_lift) * side;

                grid.draw_line_body(
                    cx,
                    cy,
                    heading,
                    span,
                    l_base,
                    0.22 * side,
                    pu,
                    pv,
                    CRAB_WE,
                    fog,
                    0,
                    hue_on,
                    hue,
                );
                grid.draw_line_body(
                    cx,
                    cy,
                    heading,
                    span,
                    pu,
                    pv,
                    mu,
                    mv,
                    CRAB_WE,
                    fog,
                    0,
                    hue_on,
                    hue,
                );

                if u_lift < 0.05 && cos_d > 0.9 {
                    let (sx, sy) = FlockState::to_world(cx, cy, heading, span, mu, mv);
                    grid.shed_at(sx, sy, 0.12 * depth, cw, ch, tuning.trail);
                }
            }
        }

        // Carapace + cheliped arms + claws
        let g_arm = 0.26 + 0.07 * alarm;
        let p_arm = 0.25 + 0.05 * alarm;
        let arm_ox = g_arm - 0.12;
        let arm_oy = p_arm - 0.17;
        let arm_l2 = arm_ox * arm_ox + arm_oy * arm_oy;
        let arm_inv_l2 = if arm_l2 > 0.0 { 1.0 / arm_l2 } else { 1.0 };
        let k_claw = 0.34 + 0.08 * alarm;
        let m_claw = 0.19 + 0.04 * alarm;
        let y_scale = 1.0 + 0.15 * alarm;
        let inv_y = 1.0 / y_scale;
        let x_pinch = 0.15 + 0.55 * alarm;

        grid.shape_creature_bounds(
            cx,
            cy,
            span,
            heading,
            id,
            0.62,
            -0.22,
            0.56,
            -0.36,
            0.36,
            1.0,
            0.0,
            fog,
            t,
            tuning.shimmer,
            tuning.sparkle,
            hue_on,
            hue,
            |h, l, _wx, _wy, ink: &mut InkSample| {
                let c = l.abs();
                let d = (h * (1.0 / 0.17)).abs();
                let u_r = c * (1.0 / 0.27);
                if d < 1.0 && u_r < 1.0 {
                    let b = if h > 0.06 {
                        0.06 * (0.5 + 0.5 * fast_cos(u_r * (PI * 7.0)))
                    } else {
                        0.0
                    };
                    if lut_sample_129(&CRAB_POW22_LUT, d) + lut_sample_129(&CRAB_POW24_LUT, u_r)
                        <= 1.0 - b
                    {
                        if spot_noise(h, l, 0.05, 0.012, id) {
                            return ink.set(CRAB_YE[0], CRAB_YE[1], CRAB_YE[2], INK_RIM, &[]);
                        }
                        if (c - 0.08).abs() < 0.01 && h > -0.08 && h < 0.05 {
                            return ink.set(
                                CRAB_YE[0],
                                CRAB_YE[1],
                                CRAB_YE[2],
                                INK_RIM,
                                &GLYPH_PIPE,
                            );
                        }
                        if in_ellipse(h, c, 0.01, 0.0, 0.1, 0.13) {
                            return ink.set(CRAB_WS[0], CRAB_WS[1], CRAB_WS[2], INK_PLAIN, &[]);
                        }
                        return ink.set(CRAB_MS[0], CRAB_MS[1], CRAB_MS[2], INK_PLAIN, &[]);
                    }
                }

                if dist_seg_t_sq_precomp(h, c, 0.12, 0.17, arm_ox, arm_oy, arm_inv_l2).0
                    < 0.034 * 0.034
                {
                    return ink.set(CRAB_ME[0], CRAB_ME[1], CRAB_ME[2], INK_PLAIN, &[]);
                }

                let dx = h - k_claw;
                let dy = c - m_claw;
                let m = (dx * cos_f - dy * sin_f) * inv_y;
                let ey = (dx * sin_f + dy * cos_f) * inv_y;
                let rx = m * (1.0 / 0.09);
                let ry = ey * (1.0 / 0.055);
                if rx * rx + ry * ry <= 1.0 {
                    if m > 0.02 && ey.abs() < x_pinch * (m - 0.02) {
                        return false;
                    }
                    if m > 0.06 {
                        return ink.set(CRAB_XS[0], CRAB_XS[1], CRAB_XS[2], INK_RIM, &[]);
                    }
                    return ink.set(CRAB_ME[0], CRAB_ME[1], CRAB_ME[2], INK_PLAIN, &[]);
                }

                false
            },
        );

        // Eyes
        let r_eye = (cw * 0.55 / span).clamp(0.06, 0.14);
        for side in [-1.0f32, 1.0] {
            let (ex, ey) = FlockState::to_world(cx, cy, heading, span, 0.2, r_eye * side);
            grid.draw_spot(ex, ey, 0x25CF, CRAB_FS, CRAB_EYE_BG, fog, hue_on, hue);
        }
    }
}

// =============================================================================
// 7. SEA TURTLES (species = 7)
// =============================================================================

const TURTLE_EYE_FG: [f32; 3] = [255.0, 218.0, 120.0];
const TURTLE_EYE_BG: [f32; 3] = [25.0, 25.0, 15.0];
const TURTLE_RIPPLE_DARK: [f32; 3] = [135.0, 230.0, 255.0];
const TURTLE_RIPPLE_LIGHT: [f32; 3] = [35.0, 140.0, 185.0];

const GLYPH_TURTLE_RIM: [u16; 2] = [b'o' as u16, b':' as u16];
const GLYPH_TURTLE_GOLD: [u16; 2] = [b'#' as u16, b'@' as u16];
const GLYPH_TURTLE_AMBER: [u16; 2] = [b'%' as u16, b'o' as u16];
const GLYPH_TURTLE_DARK: [u16; 2] = [b':' as u16, b'.' as u16];
const GLYPH_TURTLE_HEAD: [u16; 2] = [b'#' as u16, b'%' as u16];
const GLYPH_TURTLE_FLIP_EDGE: [u16; 2] = [b'o' as u16, b'.' as u16];
const GLYPH_TURTLE_TAIL: [u16; 2] = [b'.' as u16, b':' as u16];

fn step_turtles(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
    // Prune expired ripples
    let now = flock.time;
    let mut write_r = 0usize;
    let r_len = flock.ripple_len.min(flock.ripples.len());
    for i in 0..r_len {
        let rip = flock.ripples[i];
        let age = now - rip.born;
        if age <= rip.duration && age.abs() <= 30.0 {
            flock.ripples[write_r] = rip;
            write_r += 1;
        }
    }
    flock.ripple_len = write_r;

    // Separation (0.45)
    flock.separate_all(tuning, 0.45);

    let paddle_rate = tuning.p0;
    let n = flock.id.len();
    for i in 0..n {
        let is_startled = now < flock.startled_until[i];
        let rate = paddle_rate * if is_startled { 1.8 } else { 1.0 };
        flock.phase[i] += dt * 2.8 * rate;
        let stroke = flock.phase[i].sin();
        let power = if is_startled { 2.4 } else { 1.0 };
        let surge = stroke.max(0.0) * 26.0 * tuning.speed * power;

        let h_cur = flock.heading[i];
        let a = flock.cruise(tuning, flock.depth[i]);
        let sway = stroke * 0.035;
        let target_heading = flock.heading_at(tuning, flock.bias[i]) + sway;
        let target_speed = a * if is_startled { 2.2 } else { 1.0 };

        let ax = h_cur.cos() * surge
            + (target_heading.cos() * target_speed - flock.vx[i]) * tuning.grip
            + flock.acc_x[i];
        let ay = h_cur.sin() * surge
            + (target_heading.sin() * target_speed - flock.vy[i]) * tuning.grip
            + flock.acc_y[i];

        let max_spd = a * if is_startled { 2.5 } else { 1.8 };
        let spd = flock.move_creature(i, dt, max_spd, ax, ay);

        let pad = flock.span[i] * 1.5;
        if flock.passed(i, pad) {
            flock.reenter(i, tuning);
        }
        if spd > 6.0 {
            flock.face_creature(i, dt, if is_startled { 4.5 } else { 2.5 }, target_heading);
        }
    }
}

fn draw_turtles_all(
    flock: &mut FlockState,
    grid: &mut GardenGrid,
    tuning: &TuningParams,
    cw: f32,
    ch: f32,
    hue_on: bool,
    hue: &[f32; 9],
    theme_dark: bool,
) {
    // 1. Water ripples
    let now = flock.time;
    let ripple_color = if theme_dark {
        TURTLE_RIPPLE_DARK
    } else {
        TURTLE_RIPPLE_LIGHT
    };
    let cw_eff = if cw > 0.0 { cw } else { 12.0 };
    let wave_speed = 130.0f32;
    const OFFSETS: [f32; 3] = [0.0, 0.20, 0.40];

    for ri in 0..flock.ripple_len.min(flock.ripples.len()) {
        let rip = flock.ripples[ri];
        let elapsed = now - rip.born;
        if elapsed < 0.0 || elapsed > rip.duration {
            continue;
        }
        let max_radius = if rip.power > 0.0 { rip.power } else { 260.0 };

        if elapsed < 0.24 {
            let center_amp = fast_sin(elapsed * (PI / 0.24));
            let fog = (1.0 - center_amp * 1.15).max(0.0);
            grid.draw_dot(rip.x, rip.y, 0x00B7, ripple_color, fog, hue_on, hue);
        }

        for (wi, &off) in OFFSETS.iter().enumerate() {
            let wave_age = elapsed - off;
            if wave_age <= 0.0 {
                continue;
            }
            let r = wave_age * wave_speed;
            if r > max_radius {
                continue;
            }
            let decay = fast_pow_01(1.0 - r / max_radius, 1.05);
            let ease_in = (wave_age / 0.05).min(1.0);
            let amp = ease_in * decay * (1.0 - (wi as f32) * 0.18);
            if amp <= 0.02 {
                continue;
            }
            let fog = (1.0 - amp * 1.05).max(0.0);

            if r < 7.0 {
                grid.draw_dot(rip.x - r, rip.y, 0x00B7, ripple_color, fog, hue_on, hue);
                grid.draw_dot(rip.x + r, rip.y, 0x00B7, ripple_color, fog, hue_on, hue);
                grid.draw_dot(rip.x, rip.y - r * 0.72, 0x00B7, ripple_color, fog, hue_on, hue);
                grid.draw_dot(rip.x, rip.y + r * 0.72, 0x00B7, ripple_color, fog, hue_on, hue);
            } else {
                let count = ((TAU * r) / (cw_eff * 1.25)).floor().max(8.0) as usize;
                let inv_count = 1.0 / (count as f32);
                for k in 0..count {
                    let theta = (k as f32) * inv_count * TAU;
                    let cos_t = fast_cos(theta);
                    let sin_t = fast_sin(theta);
                    let px = rip.x + cos_t * r;
                    let py = rip.y + sin_t * (r * 0.72);
                    let glyph = if sin_t.abs() < 0.38 {
                        b'~' as u16
                    } else if cos_t.abs() < 0.38 {
                        if k % 2 == 0 {
                            b'-' as u16
                        } else {
                            b'~' as u16
                        }
                    } else if k % 2 == 0 {
                        0x00B7
                    } else {
                        b'.' as u16
                    };
                    grid.draw_dot(px, py, glyph, ripple_color, fog, hue_on, hue);
                }
            }
        }
    }

    // 2. Sea turtles
    let scute_detail = tuning.p2;
    let threshold = 0.22 * (2.0 - scute_detail);
    let n_creatures = flock.id.len();

    for idx in 0..n_creatures {
        let cx = flock.x[idx];
        let cy = flock.y[idx];
        let span = flock.span[idx];
        let heading = flock.heading[idx];
        let depth = flock.depth[idx];
        let id = flock.id[idx];
        let flipper_angle = fast_sin(flock.phase[idx]) * 0.42;
        let tip_x = 0.16 - flipper_angle * 0.28;
        let tip_y = 0.58 + flipper_angle * 0.08;
        let flip_ox = tip_x - 0.20;
        let flip_oy = tip_y - 0.16;
        let flip_l2 = flip_ox * flip_ox + flip_oy * flip_oy;
        let flip_inv_l2 = if flip_l2 > 0.0 { 1.0 / flip_l2 } else { 1.0 };
        let v_bound = (tip_y + 0.04).max(0.58);
        let fog = GardenGrid::fog_for(depth, tuning.fog);

        grid.shape_creature_bounds(
            cx,
            cy,
            span,
            heading,
            id,
            0.78,
            -0.52,
            0.60,
            -v_bound,
            v_bound,
            1.0,
            0.0,
            fog,
            now,
            tuning.shimmer,
            tuning.sparkle,
            hue_on,
            hue,
            |c, d, _wx, _wy, ink: &mut InkSample| {
                let ad = d.abs();

                // 1. Carapace (Shell)
                let sx = (c + 0.03) * (1.0 / 0.35);
                let sy = d / (0.27 * (1.0 - c * 0.25));
                let r2 = sx * sx + sy * sy;
                if r2 <= 1.0 {
                    if r2 > 0.82 {
                        return ink.set(75.0, 75.0, 45.0, INK_RIM, &GLYPH_TURTLE_RIM);
                    }
                    let scute =
                        fast_cos(c * 20.0) * fast_cos(d * 24.0 + fast_sin(c * 9.0) * 0.35);
                    if scute > threshold + 0.28 {
                        return ink.set(215.0, 210.0, 155.0, INK_GLOW, &GLYPH_TURTLE_GOLD);
                    } else if scute > threshold {
                        return ink.set(175.0, 145.0, 80.0, INK_PLAIN, &GLYPH_TURTLE_AMBER);
                    }
                    return ink.set(65.0, 55.0, 30.0, INK_RIM, &GLYPH_TURTLE_DARK);
                }

                // 2. Head and Neck
                if c >= 0.26 && c <= 0.40 && ad < 0.08 {
                    return ink.set(68.0, 70.0, 44.0, INK_PLAIN, &GLYPH_TURTLE_RIM);
                }
                let hx = (c - 0.46) * (1.0 / 0.12);
                let hy = d * (1.0 / 0.08);
                if hx * hx + hy * hy <= 1.0 {
                    return ink.set(85.0, 85.0, 52.0, INK_PLAIN, &GLYPH_TURTLE_HEAD);
                }

                // 3. Front Flippers
                if ad >= 0.14 {
                    let f_d2 = dist_seg_t_sq_precomp(
                        c,
                        ad,
                        0.20,
                        0.16,
                        flip_ox,
                        flip_oy,
                        flip_inv_l2,
                    )
                    .0;
                    let t_prog = ((ad - 0.16) * (1.0 / 0.42)).clamp(0.0, 1.0);
                    let scale = 1.0 - t_prog * 0.45;
                    let r_out = 0.065 * scale;
                    if f_d2 < r_out * r_out {
                        let r_in = 0.035 * scale;
                        if f_d2 < r_in * r_in {
                            return ink.set(75.0, 78.0, 48.0, INK_PLAIN, &GLYPH_TURTLE_HEAD);
                        }
                        return ink.set(52.0, 55.0, 36.0, INK_RIM, &GLYPH_TURTLE_FLIP_EDGE);
                    }
                }

                // 4. Rear Flippers
                let rx = (c + 0.36) * (1.0 / 0.11);
                let ry = (ad - 0.18) * (1.0 / 0.055);
                if rx * rx + ry * ry <= 1.0 {
                    return ink.set(60.0, 62.0, 40.0, INK_PLAIN, &GLYPH_TURTLE_AMBER);
                }

                // 5. Tail
                if c < -0.32 && c > -0.42 && ad < (0.42 + c) * 0.4 {
                    return ink.set(50.0, 52.0, 34.0, INK_RIM, &GLYPH_TURTLE_TAIL);
                }

                false
            },
        );

        // Eyes & water bubbles from flipper tips
        for side in [-1.0f32, 1.0] {
            let (ex, ey) = FlockState::to_world(cx, cy, heading, span, 0.46, 0.075 * side);
            grid.draw_spot(
                ex,
                ey,
                0x25CF,
                TURTLE_EYE_FG,
                TURTLE_EYE_BG,
                fog,
                hue_on,
                hue,
            );
            let (bx, by) = FlockState::to_world(cx, cy, heading, span, tip_x, tip_y * side);
            grid.shed_at(bx, by, 0.02 * depth, cw, ch, tuning.trail);
        }
    }
}
