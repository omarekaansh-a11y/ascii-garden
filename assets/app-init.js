// ASCII Animals - Chrome Extension Entry Point
(async () => {
  'use strict';

  // 1. Chromium SVG liquid-glass refraction filter support
  if (/Chrome\//.test(navigator.userAgent)) {
    document.documentElement.classList.add('liquid');
  }

  // 2. Storage bridge & Rust WebAssembly Engine (parallelized for instant startup)
  const wasmPromise = (async () => {
    try {
      const { default: initWasm, ...wasmExports } = await import('./rust/ascii_garden_rs.js');
      const wasmUrl = new URL('./rust/ascii_garden_rs_bg.wasm', import.meta.url);
      const wasmInitOut = await initWasm({ module_or_path: wasmUrl });
      window.__gardenWasm = { ...wasmExports, memory: wasmInitOut.memory };
    } catch (err) {
      console.warn('[ASCII Garden] Rust WebAssembly initialization fallback:', err);
    }
  })();

  if (typeof chrome !== 'undefined' && chrome.storage && chrome.storage.local) {
    // Track last values mirrored with chrome.storage.local to eliminate redundant IPC writes
    const syncedStorage = new Map();

    try {
      const all = await chrome.storage.local.get(null);
      for (const [k, v] of Object.entries(all)) {
        if (typeof k === 'string' && k.startsWith('ascii-animals:')) {
          const str = String(v);
          syncedStorage.set(k, str);
          try {
            if (localStorage.getItem(k) !== str) {
              localStorage.setItem(k, v);
            }
          } catch (e) {}
        }
      }
    } catch (err) {
      console.warn('Storage sync init error:', err);
    }

    // Intercept writes so tweaks are permanently mirrored to chrome.storage.local
    const origSet = localStorage.setItem.bind(localStorage);
    const origRemove = localStorage.removeItem.bind(localStorage);
    window.__gardenStorageProxied = true;

    localStorage.setItem = function(k, v) {
      origSet(k, v);
      if (typeof k === 'string' && k.startsWith('ascii-animals:')) {
        const str = String(v);
        if (syncedStorage.get(k) !== str) {
          syncedStorage.set(k, str);
          chrome.storage.local.set({ [k]: v });
        }
      }
    };

    localStorage.removeItem = function(k) {
      origRemove(k);
      if (typeof k === 'string' && k.startsWith('ascii-animals:')) {
        if (syncedStorage.has(k)) {
          syncedStorage.delete(k);
        }
        chrome.storage.local.remove(k);
      }
    };
  }

  await wasmPromise;

  // 3. Load engine before extension features so extension-features.js's greeting & handlers win
  await import('./index-Bc3EnHls.js');
  await import('./extension-features.js');
})();
