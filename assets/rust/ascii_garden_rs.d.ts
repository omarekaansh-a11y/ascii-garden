/* tslint:disable */
/* eslint-disable */

export class GardenEngine {
    free(): void;
    [Symbol.dispose](): void;
    clear_flags(): void;
    diffuse(dt: number, trail_fade: number): void;
    constructor(cols: number, rows: number);
    resize(cols: number, rows: number): void;
    shed(x: number, y: number, amount: number, cw: number, ch: number, trail: number): void;
    stamp(cx: number, cy: number, radius: number, amount: number, cw: number, ch: number): void;
}

export function rust_clear_flags(flags: Uint8Array): void;

export function rust_diffuse_energy(energy: Float32Array, energy_tmp: Float32Array, cols: number, rows: number, dt: number, trail_fade: number): void;

export function rust_flock_separate(xs: Float32Array | number[], ys: Float32Array | number[], depths: Float32Array | number[], spans: Float32Array | number[], acc_xs: Float32Array, acc_ys: Float32Array, separation: number, i_factor: number): void;

export function rust_integrate_motion_batch(xs: Float32Array, ys: Float32Array, vxs: Float32Array, vys: Float32Array, acc_xs: Float32Array | number[], acc_ys: Float32Array | number[], dt: number, max_speeds: Float32Array | number[], speeds_out: Float32Array): void;

export function rust_shed_energy(energy: Float32Array, cols: number, rows: number, x: number, y: number, amount: number, cw: number, ch: number, trail: number): void;

export function rust_stamp_energy(energy: Float32Array, cols: number, rows: number, cx: number, cy: number, radius: number, amount: number, cw: number, ch: number): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gardenengine_free: (a: number, b: number) => void;
    readonly gardenengine_clear_flags: (a: number) => void;
    readonly gardenengine_diffuse: (a: number, b: number, c: number) => void;
    readonly gardenengine_new: (a: number, b: number) => number;
    readonly gardenengine_resize: (a: number, b: number, c: number) => void;
    readonly gardenengine_shed: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly gardenengine_stamp: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly rust_clear_flags: (a: number, b: number, c: any) => void;
    readonly rust_diffuse_energy: (a: number, b: number, c: any, d: number, e: number, f: any, g: number, h: number, i: number, j: number) => void;
    readonly rust_flock_separate: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: any, l: number, m: number, n: any, o: number, p: number) => void;
    readonly rust_integrate_motion_batch: (a: number, b: number, c: any, d: number, e: number, f: any, g: number, h: number, i: any, j: number, k: number, l: any, m: number, n: number, o: number, p: number, q: number, r: number, s: number, t: number, u: number, v: any) => void;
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
