// The GitHub App identity of the report Worker: the JWT GitHub asks for, a PKCS#1 key as GitHub downloads it, the token kept for its hour.
import { test } from "node:test";
import assert from "node:assert/strict";
import { generateKeyPairSync, verify } from "node:crypto";
import worker from "../worker.js";
import { appJwt, bearer, forget, pkcs8 } from "../github-app.js";

const { privateKey, publicKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
const PKCS1 = privateKey.export({ type: "pkcs1", format: "pem" }), PKCS8 = privateKey.export({ type: "pkcs8", format: "pem" });
const app = { APP_ID: "123", APP_INSTALLATION_ID: "456", APP_PRIVATE_KEY: PKCS1, GITHUB_TOKEN: "personal" };
const part = (s) => JSON.parse(Buffer.from(s, "base64url").toString());
// a fake GitHub set inside each test: the root-level beforeEach of worker.test.mjs (same process, all.mjs) would replace one set here
let calls;
const github = () => {
  forget(); calls = [];
  globalThis.fetch = async (url, init) => {
    calls.push({ url, init });
    if (url.endsWith("/access_tokens")) return new Response(JSON.stringify({ token: "ghs_app", expires_at: new Date(Date.now() + 3600e3).toISOString() }), { status: 201 });
    return new Response(JSON.stringify({ number: 9, html_url: "https://github.com/x/9" }), { status: 201 });
  };
};

test("a PKCS#1 key becomes the same PKCS#8 key", () => {
  const der = Buffer.from(PKCS8.replace(/-----[^-]+-----|\s/g, ""), "base64");
  assert.deepEqual(Buffer.from(pkcs8(PKCS1)), der);
  assert.deepEqual(Buffer.from(pkcs8(PKCS8)), der);
});

test("the JWT is RS256, signed by the App key, issued in the past and short", async () => {
  const jwt = await appJwt("123", PKCS1, 1_700_000_000);
  const [h, c, s] = jwt.split(".");
  assert.deepEqual(part(h), { alg: "RS256", typ: "JWT" });
  assert.deepEqual(part(c), { iat: 1_699_999_940, exp: 1_700_000_540, iss: "123" });
  assert.ok(verify("sha256", Buffer.from(`${h}.${c}`), publicKey, Buffer.from(s, "base64url")));
});

test("with the App secrets the issue is opened with the installation token, asked once per hour, scoped to issues on this repo", async () => {
  github();
  assert.equal(await bearer(app), "ghs_app");
  assert.equal(await bearer(app), "ghs_app");
  assert.equal(calls.length, 1);
  assert.match(calls[0].url, /\/app\/installations\/456\/access_tokens$/);
  assert.deepEqual(JSON.parse(calls[0].init.body), { repositories: ["mzlab"], permissions: { issues: "write" } });
  assert.equal(await bearer(app, Date.now() + 3600e3), "ghs_app");
  assert.equal(calls.length, 2);
});

test("without them, the personal token as before; a refused App token is no issue", async () => {
  github();
  assert.equal(await bearer({ GITHUB_TOKEN: "personal" }), "personal");
  globalThis.fetch = async () => new Response("no", { status: 401 });
  assert.equal(await bearer(app), "");
});

test("the Worker opens the issue as the App", async () => {
  github();
  const rate = { limit: async () => ({ success: true }) }, cap = { idFromName: (n) => n, get: () => ({ fetch: async () => new Response("ok") }) };
  const req = new Request("https://w.example/", { method: "POST", body: JSON.stringify({ kind: "bug", title: "t", body: "b" }),
    headers: { origin: "https://freeesta.github.io", "content-type": "application/json", "cf-connecting-ip": "192.0.2.1" } });
  const r = await worker.fetch(req, { ...app, RATE: rate, RATE_ALL: rate, CAP: cap });
  assert.equal(r.status, 201);
  assert.equal(calls.at(-1).init.headers.authorization, "Bearer ghs_app");
});
