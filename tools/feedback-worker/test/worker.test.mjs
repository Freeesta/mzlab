// The report Worker with a fake GitHub (globalThis.fetch) and a fake RATE binding: what it refuses, what it defangs, what it never echoes.
import { test, beforeEach } from "node:test";
import assert from "node:assert/strict";
import worker, { defang, MAX_REQUEST } from "../worker.js";

const ORIGIN = "https://freeesta.github.io";
let sent;
beforeEach(() => {
  sent = [];
  globalThis.fetch = async (url, init) => { sent.push({ url, body: JSON.parse(init.body) }); return new Response(JSON.stringify({ number: 7, html_url: "https://github.com/x/7" }), { status: 201 }); };
});

/** A RATE binding that lets `limit` requests through per key, like Cloudflare's simple limit. */
const rate = (limit = 5) => { const n = new Map(); return { limit: async ({ key }) => { n.set(key, (n.get(key) || 0) + 1); return { success: n.get(key) <= limit }; } }; };
const env = () => ({ GITHUB_TOKEN: "t", RATE: rate() });
const post = (obj, { type = "application/json", ip = "198.51.100.7", raw } = {}) => new Request("https://w.example/", {
  method: "POST", body: raw ?? JSON.stringify(obj), headers: { origin: ORIGIN, "content-type": type, "cf-connecting-ip": ip } });
const ok = { kind: "bug", title: "Plot is empty", body: "Steps:\n1. open a file\n2. the plot stays empty\n\nBrowser: test" };

test("a plain report becomes one issue with the text unchanged", async () => {
  const r = await worker.fetch(post(ok), env());
  assert.equal(r.status, 201);
  assert.equal(sent.length, 1);
  assert.equal(sent[0].body.title, ok.title);
  assert.equal(sent[0].body.body, ok.body + "\n\n_Sent from the form, no account._");
  assert.deepEqual(sent[0].body.labels, ["bug", "from-form"]);
});

test("oversized: refused by content-length and by the bytes read, GitHub never called", async () => {
  const big = { ...ok, body: "x".repeat(MAX_REQUEST) };
  assert.equal((await worker.fetch(post(big), env())).status, 413);
  const chunked = new Request("https://w.example/", { method: "POST", headers: { origin: ORIGIN, "content-type": "application/json" }, duplex: "half",
    body: new ReadableStream({ start(c) { c.enqueue(new TextEncoder().encode(JSON.stringify(big))); c.close(); } }) });
  assert.equal(chunked.headers.get("content-length"), null);
  assert.equal((await worker.fetch(chunked, env())).status, 413);
  assert.equal(sent.length, 0);
});

test("wrong content type, extra key, wrong origin, bad json", async () => {
  assert.equal((await worker.fetch(post(ok, { type: "text/plain" }), env())).status, 415);
  assert.equal((await worker.fetch(post({ ...ok, labels: ["x"] }), env())).status, 400);
  assert.equal((await worker.fetch(post(null, { raw: "{" }), env())).status, 400);
  assert.equal((await worker.fetch(post(null, { raw: "[]" }), env())).status, 400);
  const evil = new Request("https://w.example/", { method: "POST", body: JSON.stringify(ok), headers: { origin: "https://evil.example", "content-type": "application/json" } });
  assert.equal((await worker.fetch(evil, env())).status, 403);
  assert.equal(sent.length, 0);
});

test("the 6th request in a minute from one IP is refused; another IP still passes; no binding refuses all", async () => {
  const e = env();
  for (let i = 0; i < 5; i++) assert.equal((await worker.fetch(post(ok), e)).status, 201);
  assert.equal((await worker.fetch(post(ok), e)).status, 429);
  assert.equal((await worker.fetch(post(ok, { ip: "203.0.113.9" }), e)).status, 201);
  assert.equal((await worker.fetch(post(ok), { GITHUB_TOKEN: "t" })).status, 429);
  assert.equal(sent.length, 6);
});

test("@user, #1, links and control characters in title and body are defanged", async () => {
  const r = await worker.fetch(post({ kind: "suggestion", title: "ping @someone about #1\u0007", body: "see #12 and @team, https://evil.example\u0000 x" }), env());
  assert.equal(r.status, 201);
  const { title, body } = sent[0].body;
  assert.equal(title, "ping @​someone about #​1");
  assert.ok(body.startsWith("see #​12 and @​team, https:/​/evil.example x"));
  assert.ok(!/@[A-Za-z]|#\d|https?:\/\/evil/.test(title + body));
});

test("plain text passes defang unchanged (tabs, newlines, markdown headings, unicode)", () => {
  const s = "# Steps\n\t- open the file\n- 2 peaks, m/z 300.1 at 4.2 min\nè µ −";
  assert.equal(defang(s), s);
});

test("a GitHub refusal is not echoed", async () => {
  globalThis.fetch = async () => new Response("Bad credentials for token abc", { status: 401 });
  const r = await worker.fetch(post(ok), env());
  assert.equal(r.status, 502);
  assert.ok(!(await r.text()).includes("credentials"));
});
