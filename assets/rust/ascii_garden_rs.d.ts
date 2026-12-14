/* tslint:disable */
/* eslint-disable */

/**
 * Zero-copy persistent grid & WebGL2 texture packer in WASM linear memory.
 */
export class GardenGrid {
    free(): void;
    [Symbol.dispose](): void;
    cell_color_ptr(): number;
    cell_fill_ptr(): number;
    cell_flag_ptr(): number;
    cell_glyph_ptr(): number;
    clear_energy(): void;
    clear_flags(): void;
    diffuse(dt: number, trail_fade: number): void;
    energy_ptr(): number;
    energy_tmp_ptr(): number;
    constructor(cols: number, rows: number);
    /**
     * Packs cell flags, fill rects, glyph indices, foreground colors, and trail dots
     * into two RGBA8 textures in WASM linear memory for zero-copy WebGL2 upload.
     */
    pack_webgl(time: number, trail_alpha: number): void;
    resize(cols: number, rows: number): void;
    shed(x: number, y: number, amount: number, cw: number, ch: number, trail: number): void;
    stamp(cx: number, cy: number, radius: number, amount: number, cw: number, ch: number): void;
    tex_cells_ptr(): number;
    tex_fills_ptr(): number;
}

/**
 * Complete Rust/WASM simulation + rasterization engine for ASCII Garden.
 */
export class GardenSim {
    free(): void;
    [Symbol.dispose](): void;
    creature_count(): number;
    depth_ptr(): number;
    get_creatures_ptr(): number;
    heading_ptr(): number;
    id_ptr(): number;
    mode_ptr(): number;
    constructor(species: number, seed: number);
    phase_ptr(): number;
    render_into_grid(grid: GardenGrid, dt: number, cw: number, ch: number, time: number, detail_cw: number, detail_ch: number, pack_webgl: boolean): void;
    resize(width: number, height: number): void;
    set_count_override(count: number): void;
    set_focused(focused: boolean): void;
    set_mouse(x: number, y: number, active: boolean): void;
    set_species(species: number): void;
    set_theme(dark: boolean): void;
    /**
     * Updates all tuning parameters from a flat `f32` buffer:
     * `[0..=19]` = shared (`density, corner, direction, speed, sway, spread, size, farthest, far_bias, grip, separation, hue_shift, shimmer, sparkle, fog, trail, trail_fade, grid, detail, fps`),
     * `[20..=24]` = `p0..p4`, `[25]` = `flag0`.
     */
    set_tuning_f32(buf: Float32Array | number[]): void;
    span_ptr(): number;
    species(): number;
    startle(x: number, y: number): void;
    step(dt: number): void;
    time(): number;
    vx_ptr(): number;
    vy_ptr(): number;
    x_ptr(): number;
    y_ptr(): number;
}

/**
 * Zero-copy batch state, fill-percentage, and dirty-bitmask evaluator for the Tweaks panel.
 */
export class TweaksPanel {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Computes clamped tooltip (x, y) coordinates packed as `(x & 0xffff) | ((y & 0xffff) << 16)`.
     */
    compute_tooltip_pos(row_top: number, row_height: number, drawer_left: number, tip_w: number, tip_h: number, win_h: number): number;
    /**
     * Computes a 32-bit visibility bitmask for rows intersecting `[scroll_top - pad, scroll_top + view_h + pad]`.
     */
    compute_visible_mask(scroll_top: number, view_h: number, pad: number, row_tops: Float32Array | number[], row_heights: Float32Array | number[]): number;
    fill_pcts_ptr(): number;
    constructor();
    register_knob(min: number, max: number, def_val: number, init_val: number): number;
    /**
     * Resets all registered knobs to their defaults and returns the dirty bitmask.
     */
    reset_all(): number;
    set_knob(idx: number, val: number): number;
    /**
     * Synchronizes all knob values + disabled bits in a single pass and returns a 32-bit dirty mask.
     */
    sync_knobs(values_in: Float32Array | number[], disabled_mask: number): number;
    values_ptr(): number;
}

export function rust_clear_flags(flags: Uint8Array): void;

/**
 * Computes a 3x3 luminance-preserving RGB hue-rotation matrix into `out` (length >= 9).
 */
export function rust_compute_hue_matrix(deg: number, out: Float32Array): void;

export function rust_diffuse_energy(energy: Float32Array, energy_tmp: Float32Array, cols: number, rows: number, dt: number, trail_fade: number): void;

export function rust_flock_separate(xs: Float32Array | number[], ys: Float32Array | number[], depths: Float32Array | number[], spans: Float32Array | number[], acc_xs: Float32Array, acc_ys: Float32Array, separation: number, i_factor: number): void;

export function rust_shed_energy(energy: Float32Array, cols: number, rows: number, x: number, y: number, amount: number, cw: number, ch: number, trail: number): void;

export function rust_stamp_energy(energy: Float32Array, cols: number, rows: number, cx: number, cy: number, radius: number, amount: number, cw: number, ch: number): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gardengrid_free: (a: number, b: number) => void;
    readonly __wbg_gardensim_free: (a: number, b: number) => void;
    readonly __wbg_tweakspanel_free: (a: number, b: number) => void;
    readonly gardengrid_cell_color_ptr: (a: number) => number;
    readonly gardengrid_cell_fill_ptr: (a: number) => number;
    readonly gardengrid_cell_flag_ptr: (a: number) => number;
    readonly gardengrid_cell_glyph_ptr: (a: number) => number;
    readonly gardengrid_clear_energy: (a: number) => void;
    readonly gardengrid_clear_flags: (a: number) => void;
    readonly gardengrid_diffuse: (a: number, b: number, c: number) => void;
    readonly gardengrid_energy_ptr: (a: number) => number;
    readonly gardengrid_energy_tmp_ptr: (a: number) => number;
    readonly gardengrid_new: (a: number, b: number) => number;
    readonly gardengrid_pack_webgl: (a: number, b: number, c: number) => void;
    readonly gardengrid_resize: (a: number, b: number, c: number) => void;
    readonly gardengrid_shed: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly gardengrid_stamp: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly gardengrid_tex_cells_ptr: (a: number) => number;
    readonly gardengrid_tex_fills_ptr: (a: number) => number;
    readonly gardensim_creature_count: (a: number) => number;
    readonly gardensim_depth_ptr: (a: number) => number;
    readonly gardensim_get_creatures_ptr: (a: number) => number;
    readonly gardensim_heading_ptr: (a: number) => number;
    readonly gardensim_id_ptr: (a: number) => number;
    readonly gardensim_mode_ptr: (a: number) => number;
    readonly gardensim_new: (a: number, b: number) => number;
    readonly gardensim_phase_ptr: (a: number) => number;
    readonly gardensim_render_into_grid: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => void;
    readonly gardensim_resize: (a: number, b: number, c: number) => void;
    readonly gardensim_set_count_override: (a: number, b: number) => void;
    readonly gardensim_set_focused: (a: number, b: number) => void;
    readonly gardensim_set_mouse: (a: number, b: number, c: number, d: number) => void;
    readonly gardensim_set_species: (a: number, b: number) => void;
    readonly gardensim_set_theme: (a: number, b: number) => void;
    readonly gardensim_set_tuning_f32: (a: number, b: number, c: number) => void;
    readonly gardensim_span_ptr: (a: number) => number;
    readonly gardensim_species: (a: number) => number;
    readonly gardensim_startle: (a: number, b: number, c: number) => void;
    readonly gardensim_step: (a: number, b: number) => void;
    readonly gardensim_time: (a: number) => number;
    readonly gardensim_vx_ptr: (a: number) => number;
    readonly gardensim_vy_ptr: (a: number) => number;
    readonly gardensim_x_ptr: (a: number) => number;
    readonly gardensim_y_ptr: (a: number) => number;
    readonly rust_clear_flags: (a: number, b: number, c: any) => void;
    readonly rust_compute_hue_matrix: (a: number, b: number, c: number, d: any) => void;
    readonly rust_diffuse_energy: (a: number, b: number, c: any, d: number, e: number, f: any, g: number, h: number, i: number, j: number) => void;
    readonly rust_flock_separate: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: any, l: number, m: number, n: any, o: number, p: number) => void;
    readonly rust_shed_energy: (a: number, b: number, c: any, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => void;
    readonly rust_stamp_energy: (a: number, b: number, c: any, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => void;
    readonly tweakspanel_compute_tooltip_pos: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => number;
    readonly tweakspanel_compute_visible_mask: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => number;
    readonly tweakspanel_fill_pcts_ptr: (a: number) => number;
    readonly tweakspanel_new: () => number;
    readonly tweakspanel_register_knob: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly tweakspanel_reset_all: (a: number) => number;
    readonly tweakspanel_set_knob: (a: number, b: number, c: number) => number;
    readonly tweakspanel_sync_knobs: (a: number, b: number, c: number, d: number) => number;
    readonly tweakspanel_values_ptr: (a: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
