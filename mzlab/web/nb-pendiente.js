// @ts-check
// The notebook write goes page -> engine worker -> IndexedDB, and a reload can kill it half way (the engine busy with a file): the last flush stays
// here, in localStorage, until the engine confirms it; the next page load writes it again if it is newer than the stored copy (explore.js nbSave / nbLoad).
const NBP = (() => {
  const KEY = "mzlab.nbpending";
  // View-only choices must not post a possibly stale notebook from another tab.
  // The notebook carries only the opaque slot, never a file name in localStorage.
  const key = NOMI.KEY("spectrumPrefs");
  const valid = (/** @type {unknown} */ id) => typeof id === "string" && /^[0-9a-f]{32}$/.test(id);
  function slot(/** @type {Record<string, any>} */ panel) {
    if (!valid(panel.spectrumSlot)) panel.spectrumSlot = Array.from(crypto.getRandomValues(new Uint8Array(16)), b => b.toString(16).padStart(2, "0")).join("");
    return panel.spectrumSlot;
  }
  /** @returns {Record<string, any>[]} */
  function choices() {
    const rows = JSON.parse(localStorage.getItem(key) || "[]");
    return Array.isArray(rows) ? rows.slice(-128).filter(r => valid(r?.id)) : [];
  }
  return {
    slot,
    /** Store only the changed preference group. Undo snapshots still hold their own choices. */
    rememberSpectrum(/** @type {Record<string, any>} */ p, /** @type {"view"|"filter"} */ group) {
      try {
        const id = slot(p), rows = choices(), prior = rows.find(r => r.id === id);
        const view = group === "view" ? p.spectrumView : prior?.view;
        const filter = group === "filter" ? p.spectrumFilter : prior?.filter;
        const next = rows.filter(r => r.id !== id).slice(-127);
        next.push({id, view, filter});
        localStorage.setItem(key, JSON.stringify(next));
      } catch (_) {
        // Keep the live panel usable even if this browser disallows storage.
        info(I18N.t("error.generic", {detail:I18N.t("tabp.title")}));
      }
    },
    restoreSpectrum(/** @type {Record<string, any>} */ panel) {
      if (panel?.type !== "spec" || panel.uv || !valid(panel.spectrumSlot)) return panel;
      try {
        const row = choices().find(r => r.id === panel.spectrumSlot);
        if (row) return {...panel, spectrumView:row.view, spectrumFilter:row.filter};
      } catch (_) { /* storage unavailable: keep defaults */ }
      return panel;
    },
    /** Keeps `body` (the JSON of the notebook just sent) until the engine says it has it. */
    keep(/** @type {string} */ body) { try { localStorage.setItem(KEY, body); } catch (_) { /* private mode: the engine write alone */ } },
    /** The engine has `body`: nothing to keep any more. */
    done(/** @type {string} */ body) { try { if (localStorage.getItem(KEY) === body) localStorage.removeItem(KEY); } catch (_) { /* nothing */ } },
    /** The same copy as `take` (newer than `stored`, else null) without removing it: the engine boot (lr.js) reopens its files before the notebook is read. */
    peek(/** @type {Record<string, any>} */ stored) {
      try { const raw = localStorage.getItem(KEY), q = raw ? JSON.parse(raw) : null; return q && q._t && q._t > ((stored && stored._t) || 0) ? q : null; } catch (_) { return null; }
    },
    /** The unconfirmed flush of the previous page if it is newer (time stamp `_t`) than the stored notebook `stored`, else null; it is removed either way. */
    take(/** @type {Record<string, any>} */ stored, /** @type {(j: any) => Record<string, any>} */ clean) {
      try {
        const raw = localStorage.getItem(KEY); if (!raw) return null;
        localStorage.removeItem(KEY);
        const q = clean(JSON.parse(raw));
        return q._t && q._t > (stored._t || 0) ? q : null;
      } catch (_) { return null; }
    },
  };
})();
