// Runs `parent_ms2_native` of the engine .wasm (crates/mzlab-wasm, wasm-bindgen --target nodejs) over the members of a vendor file read through
// `read(member, offset, length)`, as the engine worker reads the Files the Flow parent card picked; a `.raw` is opened on the `thermo` readers module
// registered with `native_external` as lettore-esterno.js registers it (see tests/test_parent_ms2_vendor_wasm.py).
// usage: node parent_ms2_vendor_node.js <plan.json>  plan: {pkg, thermo?, members: [{name, path}], file, scan, sample?, sha?}
// Prints parentms2/1 on standard output; an engine error is its JSON on standard error and exit 1.
const fs = require("fs"), path = require("path");
const plan = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const w = require(path.join(plan.pkg, "mzlab_wasm.js"));
if (plan.thermo) {
  const t = require(path.join(plan.thermo, "mzlab_lettori_wasm.js"));
  w.native_external((names, sizes, read) => {
    if (!Array.from(names).some(n => /\.raw$/i.test(n))) return null;
    const h = t.open(names, sizes, read);
    return { protocol: () => t.protocol(), samples: () => t.samples(h), index: c => t.index(h, c), scan: (c, k) => t.scan(h, c, k),
      scan_parts: (c, k) => t.scan_parts(h, c, k), scan_header: (c, k) => t.scan_header(h, c, k), chromatograms: c => t.chromatograms(h, c),
      chromatogram: (c, id) => t.chromatogram(h, c, id), method: c => t.method(h, c), file_header: c => t.file_header(h, c),
      missing: c => t.missing(h, c), cause: c => t.cause(h, c), close: () => t.close(h) };
  });
}
const bytes = plan.members.map(m => fs.readFileSync(m.path));
const read = (i, off, len) => new Uint8Array(bytes[i].buffer, bytes[i].byteOffset + off, len);
try {
  process.stdout.write(w.parent_ms2_native(plan.members.map(m => m.name), new Float64Array(bytes.map(b => b.length)), read,
    plan.sample ?? undefined, plan.file, plan.scan, plan.sha ?? undefined) + "\n");
} catch (e) {
  process.stderr.write(typeof e === "string" ? e : String(e)); process.exit(1);
}
