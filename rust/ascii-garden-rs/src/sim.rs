//! High-level unified WASM simulation controller (`GardenSim`) driving step + render in 2 calls/frame.

use wasm_bindgen::prelude::*;

use crate::grid::GardenGrid;
use crate::sim_types::{
    FlockState, StampEvent, TuningParams, SPECIES_BUTTERFLIES, SPECIES_CRABS, SPECIES_CRANES,
    SPECIES_DRAGONFLIES, SPECIES_FIREFLIES, SPECIES_FROGS, SPECIES_JELLYFISH, SPECIES_KOI,
    SPECIES_TURTLES,
};
use crate::tweaks::rust_compute_hue_matrix;

#[derive(Clone, Copy)]
struct SpeciesMeta {
    area: f32,
    scale: f32,
    speed: f32,
    max_count: i32,
}

#[inline]
fn species_meta(species: u8) -> SpeciesMeta {
    match species {
        SPECIES_BUTTERFLIES => SpeciesMeta {
            area: 48_000.0,
            scale: 1.0,
            speed: 90.0,
            max_count: 200,
        },
        SPECIES_KOI => SpeciesMeta {
            area: 75_000.0,
            scale: 1.15,
            speed: 50.0,
            max_count: 200,
        },
        SPECIES_JELLYFISH => SpeciesMeta {
            area: 95_000.0,
            scale: 1.6,
            speed: 55.0,
            max_count: 200,
        },
        SPECIES_DRAGONFLIES => SpeciesMeta {
            area: 150_000.0,
            scale: 2.1,
            speed: 70.0,
            max_count: 200,
        },
        SPECIES_FROGS => SpeciesMeta {
            area: 75_000.0,
            scale: 0.95,
            speed: 80.0,
            max_count: 200,
        },
        SPECIES_CRANES => SpeciesMeta {
            area: 55_000.0,
            scale: 1.45,
            speed: 85.0,
            max_count: 200,
        },
        SPECIES_CRABS => SpeciesMeta {
            area: 70_000.0,
            scale: 0.8,
            speed: 95.0,
            max_count: 200,
        },
        SPECIES_TURTLES => SpeciesMeta {
            area: 75_000.0,
            scale: 1.35,
            speed: 46.0,
            max_count: 200,
        },
        SPECIES_FIREFLIES => SpeciesMeta {
            area: 24_000.0,
            scale: 0.35,
            speed: 62.0,
            max_count: 360,
        },
        _ => SpeciesMeta {
            area: 48_000.0,
            scale: 1.0,
            speed: 90.0,
            max_count: 200,
        },
    }
}

#[cfg(feature = "full_species")]
mod species_dispatch {
    use crate::grid::GardenGrid;
    use crate::sim_types::{FlockState, TuningParams};
    use crate::{species_flyers, species_swimmers};

    #[inline(always)]
    fn is_flyer(species: u8) -> bool {
        matches!(species, 0 | 3 | 5 | 8)
    }

    #[inline]
    pub fn init_creature(flock: &mut FlockState, idx: usize, tuning: &TuningParams, entered: bool) {
        if is_flyer(flock.species) {
            species_flyers::init_creature(flock, idx, tuning, entered);
        } else {
            species_swimmers::init_creature(flock, idx, tuning, entered);
        }
    }

    #[inline]
    pub fn step(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
        if is_flyer(flock.species) {
            species_flyers::step_flyers(flock, tuning, dt);
        } else {
            species_swimmers::step_swimmers(flock, tuning, dt);
        }
    }

    #[inline]
    pub fn draw(
        flock: &mut FlockState,
        grid: &mut GardenGrid,
        tuning: &TuningParams,
        cw: f32,
        ch: f32,
        hue_on: bool,
        hue: &[f32; 9],
        theme_dark: bool,
    ) {
        if is_flyer(flock.species) {
            species_flyers::draw_flyers(flock, grid, tuning, cw, ch, hue_on, hue, theme_dark);
        } else {
            species_swimmers::draw_swimmers(flock, grid, tuning, cw, ch, hue_on, hue, theme_dark);
        }
    }

    #[inline]
    pub fn tap(flock: &mut FlockState, tuning: &TuningParams, x: f32, y: f32) -> bool {
        if is_flyer(flock.species) {
            species_flyers::tap_flyers(flock, tuning, x, y)
        } else {
            species_swimmers::tap_swimmers(flock, tuning, x, y)
        }
    }

    #[inline]
    pub fn startle(
        flock: &mut FlockState,
        idx: usize,
        dx: f32,
        dy: f32,
        r: f32,
        tuning: &TuningParams,
    ) -> bool {
        if is_flyer(flock.species) {
            species_flyers::startle_flyers(flock, idx, dx, dy, r, tuning);
        } else {
            species_swimmers::startle_swimmers(flock, idx, dx, dy, r, tuning);
        }
        true
    }
}

#[cfg(not(feature = "full_species"))]
mod species_dispatch {
    use crate::grid::GardenGrid;
    use crate::sim_types::{FlockState, TuningParams};

    #[inline]
    pub fn init_creature(flock: &mut FlockState, idx: usize, _tuning: &TuningParams, _entered: bool) {
        flock.phase[idx] = flock.rand_range(0.0, std::f32::consts::TAU);
    }

    #[inline]
    pub fn step(flock: &mut FlockState, tuning: &TuningParams, dt: f32) {
        flock.separate_all(tuning, 0.42);
        let n = flock.len();
        for i in 0..n {
            let cruise = flock.cruise(tuning, flock.depth[i]);
            let target = flock.heading_at(tuning, flock.bias[i]);
            let (sx, sy) = flock.steer_force(i, target, cruise, tuning.grip);
            let ax = flock.acc_x[i] + sx;
            let ay = flock.acc_y[i] + sy;
            let spd = flock.move_creature(i, dt, cruise * 2.0, ax, ay);
            let pad = flock.span[i];
            if flock.passed(i, pad) {
                flock.reenter(i, tuning);
            }
            if spd > 12.0 {
                let vel_ang = flock.vy[i].atan2(flock.vx[i]);
                flock.face_creature(i, dt, 7.0, vel_ang);
            }
        }
    }

    #[inline]
    pub fn draw(
        flock: &mut FlockState,
        grid: &mut GardenGrid,
        tuning: &TuningParams,
        _cw: f32,
        _ch: f32,
        hue_on: bool,
        hue: &[f32; 9],
        theme_dark: bool,
    ) {
        let fg = GardenGrid::contrast_rgb(theme_dark);
        for i in 0..flock.len() {
            let fog = GardenGrid::fog_for(flock.depth[i], tuning.fog);
            grid.draw_dot(flock.x[i], flock.y[i], b'o' as u16, fg, fog, hue_on, hue);
        }
    }

    #[inline]
    pub fn tap(_flock: &mut FlockState, _tuning: &TuningParams, _x: f32, _y: f32) -> bool {
        false
    }

    #[inline]
    pub fn startle(
        _flock: &mut FlockState,
        _idx: usize,
        _dx: f32,
        _dy: f32,
        _r: f32,
        _tuning: &TuningParams,
    ) -> bool {
        false
    }
}

/// Complete Rust/WASM simulation + rasterization engine for ASCII Garden.
#[wasm_bindgen]
pub struct GardenSim {
    flock: FlockState,
    tuning: TuningParams,
    hue: [f32; 9],
    hue_on: bool,
}

#[wasm_bindgen]
impl GardenSim {
    #[wasm_bindgen(constructor)]
    pub fn new(species: u8, seed: u32) -> GardenSim {
        let mut sim = GardenSim {
            flock: FlockState::new(species, seed as u64),
            tuning: TuningParams::default(),
            hue: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            hue_on: false,
        };
        sim.apply_species_meta(species);
        sim
    }

    fn apply_species_meta(&mut self, species: u8) {
        let meta = species_meta(species);
        self.flock.species = species;
        self.flock.sp_area = meta.area;
        self.flock.sp_scale = meta.scale;
        self.flock.sp_speed = meta.speed;
        self.flock.sp_max = meta.max_count;
    }

    pub fn set_species(&mut self, species: u8) {
        self.flock.clear_creatures();
        self.apply_species_meta(species);
        if self.flock.width > 0.0 && self.flock.height > 0.0 {
            self.flock.base_span = (self.flock.width.min(self.flock.height) * 0.2)
                .clamp(80.0, 190.0)
                * self.flock.sp_scale;
            self.flock.course = self.flock.compute_course(&self.tuning);
            self.populate(true);
        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        let first = self.flock.width == 0.0;
        self.flock.width = width;
        self.flock.height = height;
        self.flock.base_span =
            (width.min(height) * 0.2).clamp(80.0, 190.0) * self.flock.sp_scale;
        self.flock.course = self.flock.compute_course(&self.tuning);
        if first && width > 0.0 && height > 0.0 {
            self.populate(true);
        }
    }

    pub fn set_count_override(&mut self, count: i32) {
        self.flock.count_override = count;
    }

    pub fn set_theme(&mut self, dark: bool) {
        self.flock.theme_dark = dark;
    }

    pub fn set_mouse(&mut self, x: f32, y: f32, active: bool) {
        self.flock.mouse_x = x;
        self.flock.mouse_y = y;
        self.flock.mouse_active = active;
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.flock.viewport_focused = focused;
        if !focused {
            self.flock.mouse_active = false;
            self.flock.mouse_x = -1000.0;
            self.flock.mouse_y = -1000.0;
        }
    }

    /// Updates all tuning parameters from a flat `f32` buffer:
    /// `[0..=19]` = shared (`density, corner, direction, speed, sway, spread, size, farthest, far_bias, grip, separation, hue_shift, shimmer, sparkle, fog, trail, trail_fade, grid, detail, fps`),
    /// `[20..=24]` = `p0..p4`, `[25]` = `flag0`.
    pub fn set_tuning_f32(&mut self, buf: &[f32]) {
        if buf.len() > 0 {
            self.tuning.density = buf[0];
        }
        if buf.len() > 1 {
            self.tuning.corner = buf[1] >= 0.5;
        }
        if buf.len() > 2 {
            self.tuning.direction = buf[2];
        }
        if buf.len() > 3 {
            self.tuning.speed = buf[3];
        }
        if buf.len() > 4 {
            self.tuning.sway = buf[4];
        }
        if buf.len() > 5 {
            self.tuning.spread = buf[5];
        }
        if buf.len() > 6 {
            self.tuning.size = buf[6];
        }
        if buf.len() > 7 {
            self.tuning.farthest = buf[7];
        }
        if buf.len() > 8 {
            self.tuning.far_bias = buf[8];
        }
        if buf.len() > 9 {
            self.tuning.grip = buf[9];
        }
        if buf.len() > 10 {
            self.tuning.separation = buf[10];
        }
        if buf.len() > 11 {
            let prev = self.tuning.hue_shift;
            self.tuning.hue_shift = buf[11];
            if (prev - self.tuning.hue_shift).abs() > 1e-6 || !self.hue_on && self.tuning.hue_shift % 360.0 != 0.0 {
                self.hue_on = self.tuning.hue_shift % 360.0 != 0.0;
                if self.hue_on {
                    rust_compute_hue_matrix(self.tuning.hue_shift, &mut self.hue);
                } else {
                    self.hue = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
                }
            }
        }
        if buf.len() > 12 {
            self.tuning.shimmer = buf[12];
        }
        if buf.len() > 13 {
            self.tuning.sparkle = buf[13];
        }
        if buf.len() > 14 {
            self.tuning.fog = buf[14];
        }
        if buf.len() > 15 {
            self.tuning.trail = buf[15];
        }
        if buf.len() > 16 {
            self.tuning.trail_fade = buf[16];
        }
        if buf.len() > 17 {
            self.tuning.grid = buf[17];
        }
        if buf.len() > 18 {
            self.tuning.detail = buf[18];
        }
        if buf.len() > 19 {
            self.tuning.fps = buf[19];
        }
        if buf.len() > 20 {
            self.tuning.p0 = buf[20];
        }
        if buf.len() > 21 {
            self.tuning.p1 = buf[21];
        }
        if buf.len() > 22 {
            self.tuning.p2 = buf[22];
        }
        if buf.len() > 23 {
            self.tuning.p3 = buf[23];
        }
        if buf.len() > 24 {
            self.tuning.p4 = buf[24];
        }
        if buf.len() > 25 {
            self.tuning.flag0 = buf[25] >= 0.5;
        }
        self.flock.course = self.flock.compute_course(&self.tuning);
    }

    pub fn startle(&mut self, x: f32, y: f32) {
        if species_dispatch::tap(&mut self.flock, &self.tuning, x, y) {
            return;
        }
        self.flock.events.push(StampEvent {
            x,
            y,
            radius: 6,
            amount: 1.4,
        });
        let now = self.flock.time;
        let n = self.flock.len();
        for i in 0..n {
            let dx = self.flock.x[i] - x;
            let dy = self.flock.y[i] - y;
            let mut dist = (dx * dx + dy * dy).sqrt();
            if dist == 0.0 {
                dist = 1.0;
            }
            if dist > 240.0 {
                continue;
            }
            let r = 1.0 - dist / 240.0;
            let nx = dx / dist;
            let ny = dy / dist;
            if !species_dispatch::startle(&mut self.flock, i, nx, ny, r, &self.tuning) {
                let h = r * 420.0 * self.flock.depth[i];
                self.flock.vx[i] += nx * h;
                self.flock.vy[i] += ny * h;
                self.flock.startled_until[i] = now + self.flock.rand_range(0.6, 1.2);
            }
        }
    }

    fn populate(&mut self, initial: bool) {
        let scale = self.flock.sp_scale.max(0.01);
        let n = (self.flock.base_span / scale / 160.0).powi(2);
        let target = if self.flock.count_override >= 0 {
            self.flock.count_override as usize
        } else {
            let denom = (self.flock.sp_area * n).max(1.0);
            let raw = (self.flock.width * self.flock.height / denom * self.tuning.density).round()
                as i32;
            raw.clamp(1, self.flock.sp_max) as usize
        };

        while self.flock.len() > target {
            let len = self.flock.len();
            let k = ((self.flock.rand01() * len as f32) as usize).min(len - 1);
            self.flock.remove_slot(k);
        }

        while self.flock.len() < target {
            let roll = self.flock.rand01();
            let depth = self.flock.depth_of(&self.tuning, roll);
            let span = self.flock.base_span * depth * self.tuning.size;
            let id = self.flock.next_id;
            self.flock.next_id += 1;
            let ins = self.flock.roll.partition_point(|&r| r <= roll);
            self.flock.insert_slot(ins, id, roll, depth, span);
            self.flock.reenter(ins, &self.tuning);

            let entered = initial || self.flock.rand01() < 0.5;
            if entered {
                self.flock.x[ins] = self.flock.rand_range(0.0, self.flock.width);
                self.flock.y[ins] = self.flock.rand_range(0.0, self.flock.height);
            }
            species_dispatch::init_creature(&mut self.flock, ins, &self.tuning, entered);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.flock.time += dt;
        self.flock.course = self.flock.compute_course(&self.tuning);
        self.populate(false);

        let base = self.flock.base_span;
        let size = self.tuning.size;
        let n = self.flock.len();
        for i in 0..n {
            let d = self.flock.depth_of(&self.tuning, self.flock.roll[i]);
            self.flock.depth[i] = d;
            self.flock.span[i] = base * d * size;
        }

        species_dispatch::step(&mut self.flock, &self.tuning, dt);
    }

    pub fn render_into_grid(
        &mut self,
        grid: &mut GardenGrid,
        dt: f32,
        cw: f32,
        ch: f32,
        time: f32,
        detail_cw: f32,
        detail_ch: f32,
        pack_webgl: bool,
    ) {
        let use_cw = if cw > 0.0 { cw } else { detail_cw };
        let use_ch = if ch > 0.0 { ch } else { detail_ch };
        let theme_dark = self.flock.theme_dark;
        grid.set_cell_metrics(use_cw, use_ch);
        grid.set_theme_dark(theme_dark);

        for ev in self.flock.events.drain(..) {
            grid.stamp(ev.x, ev.y, ev.radius, ev.amount, use_cw, use_ch);
        }
        grid.diffuse(dt, self.tuning.trail_fade);
        grid.clear_flags();

        species_dispatch::draw(
            &mut self.flock,
            grid,
            &self.tuning,
            use_cw,
            use_ch,
            self.hue_on,
            &self.hue,
            theme_dark,
        );

        if pack_webgl {
            let trail_alpha = if theme_dark { 0.85 } else { 0.70 };
            grid.pack_webgl(time, trail_alpha);
        }
    }

    pub fn creature_count(&self) -> usize {
        self.flock.len()
    }

    pub fn get_creatures_ptr(&self) -> *const f32 {
        self.flock.x.as_ptr()
    }
    pub fn x_ptr(&self) -> *const f32 {
        self.flock.x.as_ptr()
    }
    pub fn y_ptr(&self) -> *const f32 {
        self.flock.y.as_ptr()
    }
    pub fn vx_ptr(&self) -> *const f32 {
        self.flock.vx.as_ptr()
    }
    pub fn vy_ptr(&self) -> *const f32 {
        self.flock.vy.as_ptr()
    }
    pub fn heading_ptr(&self) -> *const f32 {
        self.flock.heading.as_ptr()
    }
    pub fn depth_ptr(&self) -> *const f32 {
        self.flock.depth.as_ptr()
    }
    pub fn span_ptr(&self) -> *const f32 {
        self.flock.span.as_ptr()
    }
    pub fn id_ptr(&self) -> *const i32 {
        self.flock.id.as_ptr()
    }
    pub fn phase_ptr(&self) -> *const f32 {
        self.flock.phase.as_ptr()
    }
    pub fn mode_ptr(&self) -> *const u8 {
        self.flock.mode.as_ptr()
    }
    pub fn time(&self) -> f32 {
        self.flock.time
    }
    pub fn species(&self) -> u8 {
        self.flock.species
    }
}
