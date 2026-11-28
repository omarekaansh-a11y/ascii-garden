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

export function rust_clear_flags(flags: Uint8Array): void;

export function rust_diffuse_energy(energy: Float32Array, energy_tmp: Float32Array, cols: number, rows: number, dt: number, trail_fade: number): void;

export function rust_flock_separate(xs: Float32Array | number[], ys: Float32Array | number[], depths: Float32Array | number[], spans: Float32Array | number[], acc_xs: Float32Array, acc_ys: Float32Array, separation: number, i_factor: number): void;

export function rust_shed_energy(energy: Float32Array, cols: number, rows: number, x: number, y: number, amount: number, cw: number, ch: number, trail: number): void;

export function rust_stamp_energy(energy: Float32Array, cols: number, rows: number, cx: number, cy: number, radius: number, amount: number, cw: number, ch: number): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gardengrid_free: (a: number, b: number) => void;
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
    readonly rust_clear_flags: (a: number, b: number, c: any) => void;
    readonly rust_diffuse_energy: (a: number, b: number, c: any, d: number, e: number, f: any, g: number, h: number, i: number, j: number) => void;
    readonly rust_flock_separate: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: any, l: number, m: number, n: any, o: number, p: number) => void;
    readonly rust_shed_energy: (a: number, b: number, c: any, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => void;
    readonly rust_stamp_energy: (a: number, b: number, c: any, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number) => void;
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
