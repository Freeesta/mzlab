// Node preload for the tests that open a SCIEX `.wiff` pair on the engine .wasm (`node --require`, through NODE_OPTIONS set by `with_sciex` of cargo_util.py):
// the engine has no `.wiff` reader (core feature `wiff-reader` off), so as soon as `mzlab_wasm.js` is loaded the `sciex` readers module (nodejs package in $MZLAB_TEST_SCIEX)
// is registered with `native_external`, as lettore-esterno.js registers it for the site. A test that registers its own function afterwards replaces this one.
const Module = require("module"), path = require("path");
const dir = process.env.MZLAB_TEST_SCIEX;
const load = Module._load;
const isPair = names => names.some(n => /\.wiff$/i.test(n)) && names.some(n => /\.wiff\.scan$/i.test(n));
Module._load = function (request, parent, isMain) {
  const m = load.apply(this, arguments);
  if (dir && m && typeof m.native_external === "function" && !m.__sciexRegistered && /mzlab_wasm$/.test(String(request).replace(/\.js$/, ""))) {
    m.__sciexRegistered = true;
    const t = load.call(this, path.join(dir, "mzlab_lettori_wasm.js"), parent, false);
    m.native_external((names, sizes, read, sha1, part) => {
      if (!isPair(Array.from(names))) return null;
      const h = t.open_part ? t.open_part(names, sizes, read, (sha1 && sha1.length) ? sha1 : Array.from(names, () => ""), part ?? -1) : t.open(names, sizes, read);
      const o = { protocol: () => t.protocol(), samples: () => t.samples(h), index: c => t.index(h, c), scan: (c, k) => t.scan(h, c, k),
        scan_parts: (c, k) => t.scan_parts(h, c, k), scan_extra: (c, k) => t.scan_extra(h, c, k), scan_header: (c, k) => t.scan_header(h, c, k),
        chromatograms: c => t.chromatograms(h, c), chromatogram: (c, id) => t.chromatogram(h, c, id), method: c => t.method(h, c), file_header: c => t.file_header(h, c),
        missing: c => t.missing(h, c), cause: c => t.cause(h, c), close: () => t.close(h) };
      if (t.row_extra) o.row_extra = (c, k) => t.row_extra(h, c, k);
      return o;
    });
    // the page answers the listing and the ranges of a pair with the module's own functions (`ext.direct` of lettore-esterno.js), the engine's for any other dataset
    for (const fn of ["native_samples", "sample_ranges"]) {
      const own = m[fn];
      m[fn] = function (names, sizes, read, arg) { return (isPair(Array.from(names)) && t[fn] ? t[fn] : own)(names, sizes, read, arg); };
    }
  }
  return m;
};
