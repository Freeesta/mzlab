// The report Worker with a fake GitHub (globalThis.fetch) and a fake RATE binding: what it refuses, what it defangs, what it never echoes.
import { test, beforeEach } from "node:test";
import assert from "node:assert/strict";
import worker, { defang, ipKey, DailyCap, DAILY_MAX, MAX_REQUEST } from "../worker.js";

const ORIGIN = "https://freeesta.github.io";
let sent;
beforeEach(() => {
  sent = [];
  globalThis.fetch = async (url, init) => { sent.push({ url, body: JSON.parse(init.body) }); return new Response(JSON.stringify({ number: 7, html_url: "https://github.com/x/7" }), { status: 201 }); };
});

/** A RATE binding that lets `limit` requests through per key, like Cloudflare's simple limit. */
const rate = (limit = 3) => { const n = new Map(); return { limit: async ({ key }) => { n.set(key, (n.get(key) || 0) + 1); return { success: n.get(key) <= limit }; } }; };
/** A CAP binding backed by the real DailyCap class over an in-memory storage. */
const cap = () => { const m = new Map(), obj = new DailyCap({ storage: { get: async (k) => m.get(k), put: async (k, v) => { m.set(k, v); } } });
  return { idFromName: (n) => n, get: () => ({ fetch: (u) => obj.fetch(new Request(u)) }) }; };
const env = () => ({ GITHUB_TOKEN: "t", RATE: rate(), RATE_ALL: rate(10), CAP: cap() });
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

test("the 4th request in a minute from one IP is refused; another IP still passes; a missing binding refuses all", async () => {
  const e = env();
  for (let i = 0; i < 3; i++) assert.equal((await worker.fetch(post(ok), e)).status, 201);
  assert.equal((await worker.fetch(post(ok), e)).status, 429);
  assert.equal((await worker.fetch(post(ok, { ip: "203.0.113.9" }), e)).status, 201);
  for (const k of ["RATE", "RATE_ALL", "CAP"]) assert.equal((await worker.fetch(post(ok), { ...env(), [k]: undefined })).status, 429, k);
  assert.equal(sent.length, 4);
});

test("addresses of one IPv6 /64 share a key; IPv4 keys stay whole", async () => {
  assert.equal(ipKey("2001:db8:aa:bb:1:2:3:4"), "2001:db8:aa:bb::/64");
  assert.equal(ipKey("2001:DB8:aa:bb::99"), "2001:db8:aa:bb::/64");
  assert.equal(ipKey("2001:db8::1"), "2001:db8:0:0::/64");
  assert.equal(ipKey("198.51.100.7"), "198.51.100.7");
  assert.equal(ipKey(null), "none");
  const e = env();
  for (let i = 0; i < 3; i++) assert.equal((await worker.fetch(post(ok, { ip: `2001:db8:aa:bb::${i + 1}` }), e)).status, 201);
  assert.equal((await worker.fetch(post(ok, { ip: "2001:db8:aa:bb:ffff::1" }), e)).status, 429);
});

test("many senders: 10 a minute for all, then the daily cap holds whatever the IPs", async () => {
  let e = env();
  for (let i = 0; i < 10; i++) assert.equal((await worker.fetch(post(ok, { ip: `192.0.2.${i}` }), e)).status, 201);
  assert.equal((await worker.fetch(post(ok, { ip: "192.0.2.200" }), e)).status, 429);
  sent = [];
  e = { ...env(), RATE: rate(1e9), RATE_ALL: rate(1e9) };
  for (let i = 0; i < DAILY_MAX; i++) assert.equal((await worker.fetch(post(ok, { ip: `10.0.${i}.1` }), e)).status, 201);
  const r = await worker.fetch(post(ok, { ip: "10.9.9.9" }), e);
  assert.equal(r.status, 429);
  assert.deepEqual(await r.json(), { error: "daily limit" });
  assert.equal(sent.length, DAILY_MAX);
});

test("a refused request does not use up the day", async () => {
  const e = { ...env(), RATE: rate(1e9), RATE_ALL: rate(1e9) };
  for (let i = 0; i < DAILY_MAX + 5; i++) await worker.fetch(post({ ...ok, extra: 1 }), e);
  assert.equal((await worker.fetch(post(ok), e)).status, 201);
});

test("the desktop app origins are accepted", async () => {
  for (const origin of ["tauri://localhost", "http://tauri.localhost", "mzlab://localhost", "http://mzlab.localhost"]) {
    const r = await worker.fetch(new Request("https://w.example/", { method: "POST", body: JSON.stringify(ok), headers: { origin, "content-type": "application/json", "cf-connecting-ip": "192.0.2.1" } }), env());
    assert.equal(r.status, 201, origin);
    assert.equal(r.headers.get("access-control-allow-origin"), origin);
  }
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
