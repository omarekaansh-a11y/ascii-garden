/* @ts-self-types="./ascii_garden_rs.d.ts" */

/**
 * Zero-copy persistent grid & WebGL2 texture packer in WASM linear memory.
 */
export class GardenGrid {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        GardenGridFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_gardengrid_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    cell_color_ptr() {
        const ret = wasm.gardengrid_cell_color_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    cell_fill_ptr() {
        const ret = wasm.gardengrid_cell_fill_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    cell_flag_ptr() {
        const ret = wasm.gardengrid_cell_flag_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    cell_glyph_ptr() {
        const ret = wasm.gardengrid_cell_glyph_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    clear_energy() {
        wasm.gardengrid_clear_energy(this.__wbg_ptr);
    }
    clear_flags() {
        wasm.gardengrid_clear_flags(this.__wbg_ptr);
    }
    /**
     * @param {number} dt
     * @param {number} trail_fade
     */
    diffuse(dt, trail_fade) {
        wasm.gardengrid_diffuse(this.__wbg_ptr, dt, trail_fade);
    }
    /**
     * @returns {number}
     */
    energy_ptr() {
        const ret = wasm.gardengrid_energy_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    energy_tmp_ptr() {
        const ret = wasm.gardengrid_energy_tmp_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} cols
     * @param {number} rows
     */
    constructor(cols, rows) {
        const ret = wasm.gardengrid_new(cols, rows);
        this.__wbg_ptr = ret;
        GardenGridFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Packs cell flags, fill rects, glyph indices, foreground colors, and trail dots
     * into two RGBA8 textures in WASM linear memory for zero-copy WebGL2 upload.
     * @param {number} time
     * @param {number} trail_alpha
     */
    pack_webgl(time, trail_alpha) {
        wasm.gardengrid_pack_webgl(this.__wbg_ptr, time, trail_alpha);
    }
    /**
     * @param {number} cols
     * @param {number} rows
     */
    resize(cols, rows) {
        wasm.gardengrid_resize(this.__wbg_ptr, cols, rows);
    }
    /**
     * @param {number} x
     * @param {number} y
     * @param {number} amount
     * @param {number} cw
     * @param {number} ch
     * @param {number} trail
     */
    shed(x, y, amount, cw, ch, trail) {
        wasm.gardengrid_shed(this.__wbg_ptr, x, y, amount, cw, ch, trail);
    }
    /**
     * @param {number} cx
     * @param {number} cy
     * @param {number} radius
     * @param {number} amount
     * @param {number} cw
     * @param {number} ch
     */
    stamp(cx, cy, radius, amount, cw, ch) {
        wasm.gardengrid_stamp(this.__wbg_ptr, cx, cy, radius, amount, cw, ch);
    }
    /**
     * @returns {number}
     */
    tex_cells_ptr() {
        const ret = wasm.gardengrid_tex_cells_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    tex_fills_ptr() {
        const ret = wasm.gardengrid_tex_fills_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) GardenGrid.prototype[Symbol.dispose] = GardenGrid.prototype.free;

/**
 * Complete Rust/WASM simulation + rasterization engine for ASCII Garden.
 */
export class GardenSim {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        GardenSimFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_gardensim_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    creature_count() {
        const ret = wasm.gardensim_creature_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    depth_ptr() {
        const ret = wasm.gardensim_depth_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get_creatures_ptr() {
        const ret = wasm.gardensim_get_creatures_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    heading_ptr() {
        const ret = wasm.gardensim_heading_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    id_ptr() {
        const ret = wasm.gardensim_id_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    mode_ptr() {
        const ret = wasm.gardensim_mode_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} species
     * @param {number} seed
     */
    constructor(species, seed) {
        const ret = wasm.gardensim_new(species, seed);
        this.__wbg_ptr = ret;
        GardenSimFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @returns {number}
     */
    phase_ptr() {
        const ret = wasm.gardensim_phase_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {GardenGrid} grid
     * @param {number} dt
     * @param {number} cw
     * @param {number} ch
     * @param {number} time
     * @param {number} detail_cw
     * @param {number} detail_ch
     * @param {boolean} pack_webgl
     */
    render_into_grid(grid, dt, cw, ch, time, detail_cw, detail_ch, pack_webgl) {
        _assertClass(grid, GardenGrid);
        wasm.gardensim_render_into_grid(this.__wbg_ptr, grid.__wbg_ptr, dt, cw, ch, time, detail_cw, detail_ch, pack_webgl);
    }
    /**
     * @param {number} width
     * @param {number} height
     */
    resize(width, height) {
        wasm.gardensim_resize(this.__wbg_ptr, width, height);
    }
    /**
     * @param {number} count
     */
    set_count_override(count) {
        wasm.gardensim_set_count_override(this.__wbg_ptr, count);
    }
    /**
     * @param {boolean} focused
     */
    set_focused(focused) {
        wasm.gardensim_set_focused(this.__wbg_ptr, focused);
    }
    /**
     * @param {number} x
     * @param {number} y
     * @param {boolean} active
     */
    set_mouse(x, y, active) {
        wasm.gardensim_set_mouse(this.__wbg_ptr, x, y, active);
    }
    /**
     * @param {number} species
     */
    set_species(species) {
        wasm.gardensim_set_species(this.__wbg_ptr, species);
    }
    /**
     * @param {boolean} dark
     */
    set_theme(dark) {
        wasm.gardensim_set_theme(this.__wbg_ptr, dark);
    }
    /**
     * Updates all tuning parameters from a flat `f32` buffer:
     * `[0..=19]` = shared (`density, corner, direction, speed, sway, spread, size, farthest, far_bias, grip, separation, hue_shift, shimmer, sparkle, fog, trail, trail_fade, grid, detail, fps`),
     * `[20..=24]` = `p0..p4`, `[25]` = `flag0`.
     * @param {Float32Array | number[]} buf
     */
    set_tuning_f32(buf) {
        const ptr0 = passArrayF32ToWasm0(buf, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.gardensim_set_tuning_f32(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * @returns {number}
     */
    span_ptr() {
        const ret = wasm.gardensim_span_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    species() {
        const ret = wasm.gardensim_species(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} x
     * @param {number} y
     */
    startle(x, y) {
        wasm.gardensim_startle(this.__wbg_ptr, x, y);
    }
    /**
     * @param {number} dt
     */
    step(dt) {
        wasm.gardensim_step(this.__wbg_ptr, dt);
    }
    /**
     * @returns {number}
     */
    time() {
        const ret = wasm.gardensim_time(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    vx_ptr() {
        const ret = wasm.gardensim_vx_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    vy_ptr() {
        const ret = wasm.gardensim_vy_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    x_ptr() {
        const ret = wasm.gardensim_x_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    y_ptr() {
        const ret = wasm.gardensim_y_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) GardenSim.prototype[Symbol.dispose] = GardenSim.prototype.free;

/**
 * Zero-copy batch state, fill-percentage, and dirty-bitmask evaluator for the Tweaks panel.
 */
export class TweaksPanel {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        TweaksPanelFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_tweakspanel_free(ptr, 0);
    }
    /**
     * Computes clamped tooltip (x, y) coordinates packed as `(x & 0xffff) | ((y & 0xffff) << 16)`.
     * @param {number} row_top
     * @param {number} row_height
     * @param {number} drawer_left
     * @param {number} tip_w
     * @param {number} tip_h
     * @param {number} win_h
     * @returns {number}
     */
    compute_tooltip_pos(row_top, row_height, drawer_left, tip_w, tip_h, win_h) {
        const ret = wasm.tweakspanel_compute_tooltip_pos(this.__wbg_ptr, row_top, row_height, drawer_left, tip_w, tip_h, win_h);
        return ret >>> 0;
    }
    /**
     * Computes a 32-bit visibility bitmask for rows intersecting `[scroll_top - pad, scroll_top + view_h + pad]`.
     * @param {number} scroll_top
     * @param {number} view_h
     * @param {number} pad
     * @param {Float32Array | number[]} row_tops
     * @param {Float32Array | number[]} row_heights
     * @returns {number}
     */
    compute_visible_mask(scroll_top, view_h, pad, row_tops, row_heights) {
        const val3 = +scroll_top;
        const val4 = +view_h;
        const val5 = +pad;
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passArrayF32ToWasm0(row_tops, wasm.__wbindgen_malloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passArrayF32ToWasm0(row_heights, wasm.__wbindgen_malloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 4, 4); }
            throw e;
        }
        const ret = wasm.tweakspanel_compute_visible_mask(this.__wbg_ptr, val3, val4, val5, ptr0, len0, ptr1, len1);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    fill_pcts_ptr() {
        const ret = wasm.tweakspanel_fill_pcts_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
    constructor() {
        const ret = wasm.tweakspanel_new();
        this.__wbg_ptr = ret;
        TweaksPanelFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} min
     * @param {number} max
     * @param {number} def_val
     * @param {number} init_val
     * @returns {number}
     */
    register_knob(min, max, def_val, init_val) {
        const ret = wasm.tweakspanel_register_knob(this.__wbg_ptr, min, max, def_val, init_val);
        return ret >>> 0;
    }
    /**
     * Resets all registered knobs to their defaults and returns the dirty bitmask.
     * @returns {number}
     */
    reset_all() {
        const ret = wasm.tweakspanel_reset_all(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} idx
     * @param {number} val
     * @returns {number}
     */
    set_knob(idx, val) {
        const ret = wasm.tweakspanel_set_knob(this.__wbg_ptr, idx, val);
        return ret;
    }
    /**
     * Synchronizes all knob values + disabled bits in a single pass and returns a 32-bit dirty mask.
     * @param {Float32Array | number[]} values_in
     * @param {number} disabled_mask
     * @returns {number}
     */
    sync_knobs(values_in, disabled_mask) {
        const val2 = +disabled_mask;
        const ptr0 = passArrayF32ToWasm0(values_in, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.tweakspanel_sync_knobs(this.__wbg_ptr, ptr0, len0, val2);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    values_ptr() {
        const ret = wasm.tweakspanel_values_ptr(this.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) TweaksPanel.prototype[Symbol.dispose] = TweaksPanel.prototype.free;

/**
 * @param {Uint8Array} flags
 */
export function rust_clear_flags(flags) {
    var ptr0 = passArray8ToWasm0(flags, wasm.__wbindgen_malloc);
    var len0 = WASM_VECTOR_LEN;
    wasm.rust_clear_flags(ptr0, len0, flags);
}

/**
 * Computes a 3x3 luminance-preserving RGB hue-rotation matrix into `out` (length >= 9).
 * @param {number} deg
 * @param {Float32Array} out
 */
export function rust_compute_hue_matrix(deg, out) {
    const val2 = +deg;
    var ptr0 = passArrayF32ToWasm0(out, wasm.__wbindgen_malloc);
    var len0 = WASM_VECTOR_LEN;
    wasm.rust_compute_hue_matrix(val2, ptr0, len0, out);
}

/**
 * @param {Float32Array} energy
 * @param {Float32Array} energy_tmp
 * @param {number} cols
 * @param {number} rows
 * @param {number} dt
 * @param {number} trail_fade
 */
export function rust_diffuse_energy(energy, energy_tmp, cols, rows, dt, trail_fade) {
    const val3 = +cols;
    const val4 = +rows;
    const val5 = +dt;
    const val6 = +trail_fade;
    let ptr0, len0, ptr1, len1;
    try {
        ptr0 = passArrayF32ToWasm0(energy, wasm.__wbindgen_malloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayF32ToWasm0(energy_tmp, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 4, 4); }
        throw e;
    }
    wasm.rust_diffuse_energy(ptr0, len0, energy, ptr1, len1, energy_tmp, val3, val4, val5, val6);
}

/**
 * @param {Float32Array | number[]} xs
 * @param {Float32Array | number[]} ys
 * @param {Float32Array | number[]} depths
 * @param {Float32Array | number[]} spans
 * @param {Float32Array} acc_xs
 * @param {Float32Array} acc_ys
 * @param {number} separation
 * @param {number} i_factor
 */
export function rust_flock_separate(xs, ys, depths, spans, acc_xs, acc_ys, separation, i_factor) {
    const val7 = +separation;
    const val8 = +i_factor;
    let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3, ptr4, len4, ptr5, len5;
    try {
        ptr0 = passArrayF32ToWasm0(xs, wasm.__wbindgen_malloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayF32ToWasm0(ys, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passArrayF32ToWasm0(depths, wasm.__wbindgen_malloc);
        len2 = WASM_VECTOR_LEN;
        ptr3 = passArrayF32ToWasm0(spans, wasm.__wbindgen_malloc);
        len3 = WASM_VECTOR_LEN;
        ptr4 = passArrayF32ToWasm0(acc_xs, wasm.__wbindgen_malloc);
        len4 = WASM_VECTOR_LEN;
        ptr5 = passArrayF32ToWasm0(acc_ys, wasm.__wbindgen_malloc);
        len5 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr5) { wasm.__wbindgen_free(ptr5, len5 * 4, 4); }
        if (ptr4) { wasm.__wbindgen_free(ptr4, len4 * 4, 4); }
        if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 4, 4); }
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 4, 4); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 4, 4); }
        throw e;
    }
    wasm.rust_flock_separate(ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3, ptr4, len4, acc_xs, ptr5, len5, acc_ys, val7, val8);
}

/**
 * @param {Float32Array} energy
 * @param {number} cols
 * @param {number} rows
 * @param {number} x
 * @param {number} y
 * @param {number} amount
 * @param {number} cw
 * @param {number} ch
 * @param {number} trail
 */
export function rust_shed_energy(energy, cols, rows, x, y, amount, cw, ch, trail) {
    const val2 = +cols;
    const val3 = +rows;
    const val4 = +x;
    const val5 = +y;
    const val6 = +amount;
    const val7 = +cw;
    const val8 = +ch;
    const val9 = +trail;
    var ptr0 = passArrayF32ToWasm0(energy, wasm.__wbindgen_malloc);
    var len0 = WASM_VECTOR_LEN;
    wasm.rust_shed_energy(ptr0, len0, energy, val2, val3, val4, val5, val6, val7, val8, val9);
}

/**
 * @param {Float32Array} energy
 * @param {number} cols
 * @param {number} rows
 * @param {number} cx
 * @param {number} cy
 * @param {number} radius
 * @param {number} amount
 * @param {number} cw
 * @param {number} ch
 */
export function rust_stamp_energy(energy, cols, rows, cx, cy, radius, amount, cw, ch) {
    const val2 = +cols;
    const val3 = +rows;
    const val4 = +cx;
    const val5 = +cy;
    const val6 = +radius;
    const val7 = +amount;
    const val8 = +cw;
    const val9 = +ch;
    var ptr0 = passArrayF32ToWasm0(energy, wasm.__wbindgen_malloc);
    var len0 = WASM_VECTOR_LEN;
    wasm.rust_stamp_energy(ptr0, len0, energy, val2, val3, val4, val5, val6, val7, val8, val9);
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_copy_to_typed_array_680b191e71920dc1: function(arg0, arg1, arg2) {
            new Uint8Array(arg2.buffer, arg2.byteOffset, arg2.byteLength).set(getArrayU8FromWasm0(arg0, arg1));
        },
        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./ascii_garden_rs_bg.js": import0,
    };
}

const GardenGridFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_gardengrid_free(ptr, 1));
const GardenSimFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_gardensim_free(ptr, 1));
const TweaksPanelFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_tweakspanel_free(ptr, 1));

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new Error(`expected instance of ${klass.name}`);
    }
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passArrayF32ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 4, 4) >>> 0;
    getFloat32ArrayMemory0().set(arg, ptr / 4);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedFloat32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('ascii_garden_rs_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
