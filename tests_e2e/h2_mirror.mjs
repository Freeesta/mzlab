// Local HTTP/2 mirror of a built site with the answers GitHub Pages gives (gzip, ETag, Cache-Control max-age=600), for tests_e2e/misura_h2.py.
// HTTP/2 because the Python mirror (misura_ricarica.py) is HTTP/1.1 with 6 connections: there a page of ~250 files queues, on Pages it does not.
// Usage: node tests_e2e/h2_mirror.mjs DIR PORT KEY.pem CERT.pem [DELAY_MS] [KBPS]   (DELAY_MS waits before every answer; KBPS is one shared link). Prints «ready» once listening.
import http2 from "node:http2";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import crypto from "node:crypto";

const [dir, port, key, cert] = [path.resolve(process.argv[2]), Number(process.argv[3]), process.argv[4], process.argv[5]];
const delay = Number(process.argv[6]) || 0, kbps = Number(process.argv[7]) || 0;
const TYPES = { ".js": "application/javascript", ".mjs": "application/javascript", ".wasm": "application/wasm", ".json": "application/json", ".html": "text/html; charset=utf-8", ".css": "text/css",
  ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2", ".ico": "image/x-icon", ".webmanifest": "application/manifest+json", ".txt": "text/plain", ".md": "text/markdown", ".csv": "text/csv" };
const ZIPPED = /^(text\/|application\/(javascript|json|wasm|manifest\+json)|image\/svg)/;
const cache = new Map();
let busyUntil = 0;   // the shared link: answers leave one after the other at KBPS

const entry = (p) => {
  let e = cache.get(p);
  if (!e) {
    const raw = fs.readFileSync(p), type = TYPES[path.extname(p)] || "application/octet-stream";
    e = { raw, gz: ZIPPED.test(type) ? zlib.gzipSync(raw, { level: 6 }) : null, type, etag: 'W/"' + crypto.createHash("sha1").update(raw).digest("hex").slice(0, 16) + '"' };
    cache.set(p, e);
  }
  return e;
};

const server = http2.createSecureServer({ key: fs.readFileSync(key), cert: fs.readFileSync(cert) });
server.on("stream", (stream, head) => {
  stream.on("error", () => { /* the browser closed with this answer still open */ });
  let rel = decodeURIComponent(String(head[":path"]).split("?")[0]).replace(/^\/mzlab\//, "/").replace(/^\//, "");
  if (rel === "" || rel.endsWith("/")) rel += "index.html";
  const p = path.join(dir, rel);
  const answer = () => {
    try {
      if (!p.startsWith(dir + path.sep) || !fs.existsSync(p) || !fs.statSync(p).isFile()) { stream.respond({ ":status": 404, "content-length": 0 }); stream.end(); return; }
      const e = entry(p);
      if (head["if-none-match"] === e.etag) { stream.respond({ ":status": 304, etag: e.etag, "cache-control": "max-age=600" }); stream.end(); return; }
      const zipped = e.gz && /gzip/.test(String(head["accept-encoding"] || "")), body = zipped ? e.gz : e.raw;
      const out = { ":status": 200, "content-type": e.type, "content-length": body.length, etag: e.etag, "cache-control": "max-age=600" };
      if (zipped) out["content-encoding"] = "gzip";
      let wait = 0;
      if (kbps) { const now = Date.now(); busyUntil = Math.max(now, busyUntil) + body.length * 8 / kbps; wait = busyUntil - now; }
      setTimeout(() => { try { stream.respond(out); stream.end(body); } catch (_) { /* the page left */ } }, wait);
    } catch (_) { /* the page left */ }
  };
  setTimeout(answer, delay);
});
server.listen(port, "127.0.0.1", () => console.log("ready"));
