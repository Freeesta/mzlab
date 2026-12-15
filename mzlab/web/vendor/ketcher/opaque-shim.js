// Opaque-origin frame (no allow-same-origin): storage is refused there, so Ketcher gets in-memory ones (SEC-DRAW-FRAME-ORIGIN).
(function () {
  for (const k of ["localStorage", "sessionStorage"]) {
    try { void window[k]; } catch (_) {
      const m = new Map();
      Object.defineProperty(window, k, { configurable: true, value: { getItem: (a) => (m.has(a) ? m.get(a) : null), setItem: (a, v) => { m.set(a, String(v)); }, removeItem: (a) => { m.delete(a); }, clear: () => m.clear(), key: (i) => [...m.keys()][i] ?? null, get length() { return m.size; } } });
    }
  }
})();
