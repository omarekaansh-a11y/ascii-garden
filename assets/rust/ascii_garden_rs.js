/* @ts-self-types="./ascii_garden_rs.d.ts" */

export class GardenEngine {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        GardenEngineFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_gardenengine_free(ptr, 0);
    }
    clear_flags() {
        wasm.gardenengine_clear_flags(this.__wbg_ptr);
    }
    /**
     * @param {number} dt
     * @param {number} trail_fade
     */
    diffuse(dt, trail_fade) {
        wasm.gardenengine_diffuse(this.__wbg_ptr, dt, trail_fade);
    }
    /**
     * @param {number} cols
     * @param {number} rows
     */
    constructor(cols, rows) {
        const ret = wasm.gardenengine_new(cols, rows);
        this.__wbg_ptr = ret;
        GardenEngineFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} cols
     * @param {number} rows
     */
    resize(cols, rows) {
        wasm.gardenengine_resize(this.__wbg_ptr, cols, rows);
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
        wasm.gardenengine_shed(this.__wbg_ptr, x, y, amount, cw, ch, trail);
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
        wasm.gardenengine_stamp(this.__wbg_ptr, cx, cy, radius, amount, cw, ch);
    }
}
if (Symbol.dispose) GardenEngine.prototype[Symbol.dispose] = GardenEngine.prototype.free;

/**
 * @param {Uint8Array} flags
 */
export function rust_clear_flags(flags) {
    var ptr0 = passArray8ToWasm0(flags, wasm.__wbindgen_malloc);
    var len0 = WASM_VECTOR_LEN;
    wasm.rust_clear_flags(ptr0, len0, flags);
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
 * @param {Float32Array} xs
 * @param {Float32Array} ys
 * @param {Float32Array} vxs
 * @param {Float32Array} vys
 * @param {Float32Array | number[]} acc_xs
 * @param {Float32Array | number[]} acc_ys
 * @param {number} dt
 * @param {Float32Array | number[]} max_speeds
 * @param {Float32Array} speeds_out
 */
export function rust_integrate_motion_batch(xs, ys, vxs, vys, acc_xs, acc_ys, dt, max_speeds, speeds_out) {
    const val9 = +dt;
    let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3, ptr4, len4, ptr5, len5, ptr6, len6, ptr7, len7;
    try {
        ptr0 = passArrayF32ToWasm0(xs, wasm.__wbindgen_malloc);
        len0 = WASM_VECTOR_LEN;
        ptr1 = passArrayF32ToWasm0(ys, wasm.__wbindgen_malloc);
        len1 = WASM_VECTOR_LEN;
        ptr2 = passArrayF32ToWasm0(vxs, wasm.__wbindgen_malloc);
        len2 = WASM_VECTOR_LEN;
        ptr3 = passArrayF32ToWasm0(vys, wasm.__wbindgen_malloc);
        len3 = WASM_VECTOR_LEN;
        ptr4 = passArrayF32ToWasm0(acc_xs, wasm.__wbindgen_malloc);
        len4 = WASM_VECTOR_LEN;
        ptr5 = passArrayF32ToWasm0(acc_ys, wasm.__wbindgen_malloc);
        len5 = WASM_VECTOR_LEN;
        ptr6 = passArrayF32ToWasm0(max_speeds, wasm.__wbindgen_malloc);
        len6 = WASM_VECTOR_LEN;
        ptr7 = passArrayF32ToWasm0(speeds_out, wasm.__wbindgen_malloc);
        len7 = WASM_VECTOR_LEN;
    } catch (e) {
        if (ptr7) { wasm.__wbindgen_free(ptr7, len7 * 4, 4); }
        if (ptr6) { wasm.__wbindgen_free(ptr6, len6 * 4, 4); }
        if (ptr5) { wasm.__wbindgen_free(ptr5, len5 * 4, 4); }
        if (ptr4) { wasm.__wbindgen_free(ptr4, len4 * 4, 4); }
        if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 4, 4); }
        if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 4, 4); }
        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }
        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 4, 4); }
        throw e;
    }
    wasm.rust_integrate_motion_batch(ptr0, len0, xs, ptr1, len1, ys, ptr2, len2, vxs, ptr3, len3, vys, ptr4, len4, ptr5, len5, val9, ptr6, len6, ptr7, len7, speeds_out);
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

const GardenEngineFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_gardenengine_free(ptr, 1));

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
