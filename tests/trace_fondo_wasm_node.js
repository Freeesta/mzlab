// Runs `trace_fondo` of the engine .wasm (built with wasm-bindgen --target nodejs) on a trace: argv = pkg folder, JSON { x, y, params }; prints { ok, h, y }.
const { trace_fondo } = require(require("path").resolve(process.argv[2], "mzlab_wasm.js"));
const { x, y, params } = JSON.parse(process.argv[3]);
const out = new Float64Array(8 + y.length), ok = trace_fondo(Float64Array.from(x), Float64Array.from(y), Float64Array.from(params.map(v => (v === null ? NaN : v))), out);
console.log(JSON.stringify({ ok, h: Array.from(out.subarray(0, 8), v => (Number.isNaN(v) ? null : v)), y: Array.from(out.subarray(8)) }));
