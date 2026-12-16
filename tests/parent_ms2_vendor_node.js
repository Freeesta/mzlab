// Runs `parent_ms2_native` of the engine .wasm (crates/mzlab-wasm, wasm-bindgen --target nodejs) over the members of a vendor file read through
// `read(member, offset, length)`, as the engine worker reads the Files the Flow parent card picked; a `.raw` (`thermo`) or a `.D` (`agilent`) is opened on its readers module
// registered with `native_external` as lettore-esterno.js registers it (see tests/test_parent_ms2_vendor_wasm.py).
// usage: node parent_ms2_vendor_node.js <plan.json>  plan: {pkg, thermo?, agilent?, sciex?, members: [{name, path}], file, scan, sample?, sha?}
// Prints parentms2/1 on standard output; an engine error is its JSON on standard error and exit 1.
const fs = require("fs"), path = require("path");
const plan = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const w = require(path.join(plan.pkg, "mzlab_wasm.js"));
// the readers modules the engine does not carry: a Thermo `.raw` (`thermo`), an Agilent `.D` (`agilent`) and a SCIEX `.wiff` pair (`sciex`), each opened as lettore-esterno.js opens its family
const mods = [[plan.thermo, names => names.some(n => /\.raw$/i.test(n))],
  [plan.agilent, names => names.some(n => /(^|[/\\])acqdata[/\\]msscan\.bin$/i.test(n) || /(^|[/\\])(data\.ms|msd1\.ms)$/i.test(n))],
  [plan.sciex, names => names.some(n => /\.wiff$/i.test(n)) && names.some(n => /\.wiff\.scan$/i.test(n))]]
  .filter(([dir]) => dir).map(([dir, takes]) => [require(path.join(dir, "mzlab_lettori_wasm.js")), takes]);
if (mods.length) {
  w.native_external((names, sizes, read) => {
    const m = mods.find(([, takes]) => takes(Array.from(names)));
    if (!m) return null;
    const t = m[0], h = t.open(names, sizes, read);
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
