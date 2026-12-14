//! Shared SoA simulation state, tuning parameters, ink samples, and physics helpers.

use std::f32::consts::{PI, TAU};

use crate::boids::{check_passed, compute_flock_separation_with_scratch, integrate_motion, BoidScratch};

pub const INK_PLAIN: u8 = 0;
pub const INK_RIM: u8 = 1;
pub const INK_DEEP: u8 = 2;
pub const INK_SHIMMER: u8 = 3;
pub const INK_SHELL: u8 = 4;
pub const INK_TINT: u8 = 5;
pub const INK_DARK: u8 = 6;
pub const INK_GLOW: u8 = 7;

pub const SPECIES_BUTTERFLIES: u8 = 0;
pub const SPECIES_KOI: u8 = 1;
pub const SPECIES_JELLYFISH: u8 = 2;
pub const SPECIES_DRAGONFLIES: u8 = 3;
pub const SPECIES_FROGS: u8 = 4;
pub const SPECIES_CRANES: u8 = 5;
pub const SPECIES_CRABS: u8 = 6;
pub const SPECIES_TURTLES: u8 = 7;
pub const SPECIES_FIREFLIES: u8 = 8;

/// Zero-allocation ink sample populated by species shape probes.
#[derive(Clone, Copy)]
pub struct InkSample {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub kind: u8,
    pub glyphs: &'static [u16],
    pub au: f32,
    pub av: f32,
}

impl InkSample {
    pub const EMPTY: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        kind: INK_PLAIN,
        glyphs: &[],
        au: 0.0,
        av: 0.0,
    };

    #[inline(always)]
    pub fn set(&mut self, r: f32, g: f32, b: f32, kind: u8, glyphs: &'static [u16]) -> bool {
        self.r = r;
        self.g = g;
        self.b = b;
        self.kind = kind;
        self.glyphs = glyphs;
        true
    }
}

/// Interactive water/light ripple emitted on pointer taps.
#[derive(Clone, Copy, Default)]
pub struct Ripple {
    pub x: f32,
    pub y: f32,
    pub born: f32,
    pub duration: f32,
    pub power: f32,
}

/// Energy stamp event flushed to `GardenGrid::stamp` during render.
#[derive(Clone, Copy, Default)]
pub struct StampEvent {
    pub x: f32,
    pub y: f32,
    pub radius: i32,
    pub amount: f32,
}

/// Interactive food pellet for Koi (`species = 1`).
#[derive(Clone, Copy, Default)]
pub struct FoodPellet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub born: f32,
}

/// Unified tuning parameter block passed from JS as a flat `f32` buffer.
///
/// Species-specific mappings (`p0..p4`, `flag0`):
/// - `0=butterflies`: `p0=flutter, p1=glide, p2=flapRate`
/// - `1=koi`: `p0=meander, p1=tailBeat, p2=foodRange`
/// - `2=jellyfish`: `p0=pulseRate, p1=pulsePower, p2=pulseGlow, p3=tentacles`
/// - `3=dragonflies`: `p0=hover, p1=cruising, p2=dart, p3=wingbeat`
/// - `4=frogs`: `p0=hop, p1=leap, p2=height`
/// - `5=cranes`: `p0=wingbeat, p1=glide, flag0=foldFlap`
/// - `6=crabs`: `p0=burst, p1=rest, p2=legSpeed, p3=scare`
/// - `7=turtles`: `p0=paddleRate, p1=glide, p2=scuteDetail`
/// - `8=fireflies`: `p0=flashRate, p1=synchrony, p2=glowRadius, p3=hoverPause, p4=clickScatter`
#[derive(Clone, Copy)]
pub struct TuningParams {
    pub density: f32,
    pub corner: bool,
    pub direction: f32,
    pub speed: f32,
    pub sway: f32,
    pub spread: f32,
    pub size: f32,
    pub farthest: f32,
    pub far_bias: f32,
    pub grip: f32,
    pub separation: f32,
    pub hue_shift: f32,
    pub shimmer: f32,
    pub sparkle: f32,
    pub fog: f32,
    pub trail: f32,
    pub trail_fade: f32,
    pub grid: f32,
    pub detail: f32,
    pub fps: f32,
    pub p0: f32,
    pub p1: f32,
    pub p2: f32,
    pub p3: f32,
    pub p4: f32,
    pub flag0: bool,
}

impl Default for TuningParams {
    fn default() -> Self {
        Self {
            density: 1.0,
            corner: false,
            direction: 49.0,
            speed: 1.0,
            sway: 0.04,
            spread: 0.06,
            size: 1.0,
            farthest: 0.45,
            far_bias: 1.6,
            grip: 2.0,
            separation: 300.0,
            hue_shift: 0.0,
            shimmer: 0.3,
            sparkle: 0.12,
            fog: 0.75,
            trail: 1.0,
            trail_fade: 1.3,
            grid: 1.05,
            detail: 1.3,
            fps: 60.0,
            p0: 0.0,
            p1: 0.0,
            p2: 0.0,
            p3: 0.0,
            p4: 0.0,
            flag0: false,
        }
    }
}

/// Persistent Struct-of-Arrays (SoA) simulation state for all creatures in linear memory.
pub struct FlockState {
    pub species: u8,
    pub width: f32,
    pub height: f32,
    pub time: f32,
    pub course: f32,
    pub base_span: f32,
    pub sp_speed: f32,
    pub sp_area: f32,
    pub sp_scale: f32,
    pub sp_max: i32,
    pub count_override: i32,
    pub theme_dark: bool,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_active: bool,
    pub viewport_focused: bool,
    pub next_id: i32,
    pub rng_state: u64,

    pub id: Vec<i32>,
    pub roll: Vec<f32>,
    pub depth: Vec<f32>,
    pub span: Vec<f32>,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub heading: Vec<f32>,
    pub bias: Vec<f32>,
    pub startled_until: Vec<f32>,
    pub acc_x: Vec<f32>,
    pub acc_y: Vec<f32>,
    pub phase: Vec<f32>,
    pub open_amt: Vec<f32>,
    pub glide: Vec<f32>,
    pub until: Vec<f32>,
    pub fa: Vec<f32>,
    pub fb: Vec<f32>,
    pub fc: Vec<f32>,
    pub fd: Vec<f32>,
    pub fe: Vec<f32>,
    pub ff: Vec<f32>,
    pub mode: Vec<u8>,
    pub koi_nodes: Vec<f32>,

    pub ripples: [Ripple; 8],
    pub ripple_len: usize,
    pub foods: [FoodPellet; 64],
    pub food_len: usize,
    pub events: Vec<StampEvent>,
    pub sep_scratch: BoidScratch,
}

impl FlockState {
    pub fn new(species: u8, seed: u64) -> Self {
        let rng = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Self {
            species,
            width: 0.0,
            height: 0.0,
            time: 0.0,
            course: -49.0 * PI / 180.0,
            base_span: 120.0,
            sp_speed: 90.0,
            sp_area: 48_000.0,
            sp_scale: 1.0,
            sp_max: 200,
            count_override: -1,
            theme_dark: true,
            mouse_x: -1000.0,
            mouse_y: -1000.0,
            mouse_active: false,
            viewport_focused: true,
            next_id: 1,
            rng_state: rng,

            id: Vec::new(),
            roll: Vec::new(),
            depth: Vec::new(),
            span: Vec::new(),
            x: Vec::new(),
            y: Vec::new(),
            vx: Vec::new(),
            vy: Vec::new(),
            heading: Vec::new(),
            bias: Vec::new(),
            startled_until: Vec::new(),
            acc_x: Vec::new(),
            acc_y: Vec::new(),
            phase: Vec::new(),
            open_amt: Vec::new(),
            glide: Vec::new(),
            until: Vec::new(),
            fa: Vec::new(),
            fb: Vec::new(),
            fc: Vec::new(),
            fd: Vec::new(),
            fe: Vec::new(),
            ff: Vec::new(),
            mode: Vec::new(),
            koi_nodes: Vec::new(),

            ripples: [Ripple::default(); 8],
            ripple_len: 0,
            foods: [FoodPellet::default(); 64],
            food_len: 0,
            events: Vec::with_capacity(16),
            sep_scratch: BoidScratch::default(),
        }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.id.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.id.is_empty()
    }

    /// Fast xorshift64* PRNG returning uniform `[0.0, 1.0)`.
    #[inline(always)]
    pub fn rand01(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 40) as u32) as f32 * (1.0 / 16777216.0)
    }

    #[inline(always)]
    pub fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.rand01() * (hi - lo)
    }

    #[inline(always)]
    pub fn depth_of(&self, t: &TuningParams, roll: f32) -> f32 {
        t.farthest + (1.0 - t.farthest) * roll.powf(t.far_bias)
    }

    #[inline(always)]
    pub fn cruise(&self, t: &TuningParams, depth: f32) -> f32 {
        self.sp_speed * (0.55 + 0.45 * depth) * t.speed
    }

    #[inline(always)]
    pub fn compute_course(&self, t: &TuningParams) -> f32 {
        if t.corner {
            (-self.height).atan2(self.width)
        } else {
            -t.direction * (PI / 180.0)
        }
    }

    #[inline(always)]
    pub fn heading_at(&self, t: &TuningParams, bias: f32) -> f32 {
        let e = self.time;
        self.course + t.sway * ((e * 0.13).sin() + 0.5 * (e * 0.31 + 1.7).sin()) + bias * t.spread
    }

    #[inline]
    pub fn separate_all(&mut self, t: &TuningParams, i_factor: f32) {
        self.acc_x.fill(0.0);
        self.acc_y.fill(0.0);
        compute_flock_separation_with_scratch(
            &self.x,
            &self.y,
            &self.depth,
            &self.span,
            &mut self.acc_x,
            &mut self.acc_y,
            t.separation,
            i_factor,
            &mut self.sep_scratch,
        );
    }

    #[inline(always)]
    pub fn steer_force(&self, idx: usize, target_angle: f32, target_speed: f32, grip: f32) -> (f32, f32) {
        (
            (target_angle.cos() * target_speed - self.vx[idx]) * grip,
            (target_angle.sin() * target_speed - self.vy[idx]) * grip,
        )
    }

    #[inline(always)]
    pub fn passed(&self, idx: usize, pad_span: f32) -> bool {
        check_passed(
            self.x[idx],
            self.y[idx],
            self.width,
            self.height,
            pad_span,
            self.course,
        )
    }

    #[inline]
    pub fn reenter(&mut self, idx: usize, t: &TuningParams) {
        let n = self.course;
        let a = self.span[idx] * 0.6;
        let o = n.cos();
        let r = n.sin();
        let h = self.height * o.abs();
        let l = self.width * r.abs();
        if self.rand01() * (h + l) < h {
            self.x[idx] = if o >= 0.0 { -a } else { self.width + a };
            self.y[idx] = self.rand_range(0.0, self.height);
        } else {
            self.x[idx] = self.rand_range(0.0, self.width);
            self.y[idx] = if r <= 0.0 { self.height + a } else { -a };
        }
        let c = self.cruise(t, self.depth[idx]);
        self.heading[idx] = n;
        self.vx[idx] = o * c;
        self.vy[idx] = r * c;
        self.bias[idx] = self.rand_range(-1.0, 1.0);
    }

    #[inline(always)]
    pub fn move_creature(&mut self, idx: usize, dt: f32, max_speed: f32, ax: f32, ay: f32) -> f32 {
        let boost = if self.time < self.startled_until[idx] { 300.0 } else { 0.0 };
        integrate_motion(
            &mut self.x[idx],
            &mut self.y[idx],
            &mut self.vx[idx],
            &mut self.vy[idx],
            ax,
            ay,
            dt,
            max_speed + boost,
        )
    }

    #[inline(always)]
    pub fn face_creature(&mut self, idx: usize, dt: f32, turn_rate: f32, target_heading: f32) {
        let limit = turn_rate * dt;
        let diff = wrap_angle_diff(self.heading[idx], target_heading).clamp(-limit, limit);
        self.heading[idx] += diff;
    }

    #[inline(always)]
    pub fn to_world(cx: f32, cy: f32, heading: f32, span: f32, u: f32, v: f32) -> (f32, f32) {
        let c = heading.cos();
        let s = heading.sin();
        (cx + (u * c - v * s) * span, cy + (u * s + v * c) * span)
    }

    #[inline]
    pub fn push_ripple(&mut self, x: f32, y: f32, duration: f32, power: f32) {
        let r = Ripple {
            x,
            y,
            born: self.time,
            duration,
            power,
        };
        if self.ripple_len < 8 {
            self.ripples[self.ripple_len] = r;
            self.ripple_len += 1;
        } else {
            self.ripples.copy_within(1..8, 0);
            self.ripples[7] = r;
        }
    }

    #[inline]
    pub fn prune_ripples(&mut self) {
        let now = self.time;
        let mut i = 0;
        while i < self.ripple_len {
            let age = now - self.ripples[i].born;
            if age > self.ripples[i].duration || age.abs() > 30.0 {
                self.ripples.copy_within((i + 1)..self.ripple_len, i);
                self.ripple_len -= 1;
            } else {
                i += 1;
            }
        }
    }

    pub fn clear_creatures(&mut self) {
        self.id.clear();
        self.roll.clear();
        self.depth.clear();
        self.span.clear();
        self.x.clear();
        self.y.clear();
        self.vx.clear();
        self.vy.clear();
        self.heading.clear();
        self.bias.clear();
        self.startled_until.clear();
        self.acc_x.clear();
        self.acc_y.clear();
        self.phase.clear();
        self.open_amt.clear();
        self.glide.clear();
        self.until.clear();
        self.fa.clear();
        self.fb.clear();
        self.fc.clear();
        self.fd.clear();
        self.fe.clear();
        self.ff.clear();
        self.mode.clear();
        self.koi_nodes.clear();
        self.ripple_len = 0;
        self.food_len = 0;
        self.events.clear();
    }

    pub fn insert_slot(&mut self, pos: usize, id: i32, roll: f32, depth: f32, span: f32) {
        self.id.insert(pos, id);
        self.roll.insert(pos, roll);
        self.depth.insert(pos, depth);
        self.span.insert(pos, span);
        self.x.insert(pos, 0.0);
        self.y.insert(pos, 0.0);
        self.vx.insert(pos, 0.0);
        self.vy.insert(pos, 0.0);
        self.heading.insert(pos, 0.0);
        self.bias.insert(pos, 0.0);
        self.startled_until.insert(pos, 0.0);
        self.acc_x.insert(pos, 0.0);
        self.acc_y.insert(pos, 0.0);
        self.phase.insert(pos, 0.0);
        self.open_amt.insert(pos, 1.0);
        self.glide.insert(pos, 0.0);
        self.until.insert(pos, 0.0);
        self.fa.insert(pos, 0.0);
        self.fb.insert(pos, 0.0);
        self.fc.insert(pos, 0.0);
        self.fd.insert(pos, 0.0);
        self.fe.insert(pos, 0.0);
        self.ff.insert(pos, 0.0);
        self.mode.insert(pos, 0);

        let node_off = pos * 28;
        let old_len = self.koi_nodes.len();
        self.koi_nodes.resize(old_len + 28, 0.0);
        if node_off < old_len {
            self.koi_nodes.copy_within(node_off..old_len, node_off + 28);
            self.koi_nodes[node_off..node_off + 28].fill(0.0);
        }
    }

    pub fn remove_slot(&mut self, pos: usize) {
        self.id.remove(pos);
        self.roll.remove(pos);
        self.depth.remove(pos);
        self.span.remove(pos);
        self.x.remove(pos);
        self.y.remove(pos);
        self.vx.remove(pos);
        self.vy.remove(pos);
        self.heading.remove(pos);
        self.bias.remove(pos);
        self.startled_until.remove(pos);
        self.acc_x.remove(pos);
        self.acc_y.remove(pos);
        self.phase.remove(pos);
        self.open_amt.remove(pos);
        self.glide.remove(pos);
        self.until.remove(pos);
        self.fa.remove(pos);
        self.fb.remove(pos);
        self.fc.remove(pos);
        self.fd.remove(pos);
        self.fe.remove(pos);
        self.ff.remove(pos);
        self.mode.remove(pos);

        let node_off = pos * 28;
        let old_len = self.koi_nodes.len();
        if node_off + 28 <= old_len {
            self.koi_nodes.copy_within((node_off + 28)..old_len, node_off);
            self.koi_nodes.truncate(old_len - 28);
        }
    }
}

/// Shortest signed angular difference `to - from` wrapped into `[-PI, PI]`.
#[inline(always)]
pub fn wrap_angle_diff(from: f32, to: f32) -> f32 {
    let mut s = (to - from) % TAU;
    if s > PI {
        s -= TAU;
    }
    if s < -PI {
        s += TAU;
    }
    s
}

/// Smoothstep matching JS `ht(edge0, edge1, x)`.
#[inline(always)]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Deterministic 3D hash matching JS `W(t, e, s)` in `[0.0, 1.0)`.
#[inline(always)]
pub fn fast_hash3(t: i32, e: i32, s: i32) -> f32 {
    let mut i = t
        .wrapping_mul(374761393)
        ^ e.wrapping_mul(668265263)
        ^ s.wrapping_mul(1442695041);
    i = (i ^ ((i as u32) >> 13) as i32).wrapping_mul(1274126177);
    i ^= ((i as u32) >> 16) as i32;
    ((i as u32) as f64 / 4294967296.0) as f32
}
