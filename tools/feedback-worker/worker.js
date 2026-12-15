// Cloudflare Worker «mzlab-feedback»: one JSON POST {kind, title, body} of the report panel (mzlab/web/bug-report.js) -> one labelled issue of
// mzCommons/mzlab, opened by a GitHub App when its secrets are set (github-app.js), else with GITHUB_TOKEN; bindings RATE, RATE_ALL, CAP. Logs nothing.
// Origin is only a browser courtesy (any script forges it). Three limits stop a flood: per IP (an IPv6 /64 counts as one), for everyone per
// minute, and a hard number of issues per UTC day (CAP, one Durable Object: the only count that many IPs together cannot pass). The text is
// defanged so an issue cannot notify a person (@name), link another issue (#123) or carry a live link; GitHub's error text is never echoed.
import { bearer } from "./github-app.js";

const REPO = "mzCommons/mzlab";
// the site, a local copy, and the desktop app (its page origins as crates/mzlab-desktop/src/links.rs APP_ORIGINS lists them)
const ORIGINS = ["https://mzcommons.github.io", "https://freeesta.github.io", "http://127.0.0.1", "http://localhost", "tauri://localhost", "http://tauri.localhost",
  "https://tauri.localhost", "mzlab://localhost", "http://mzlab.localhost", "https://mzlab.localhost"];
const LABEL = { bug: "bug", suggestion: "suggestion" };
export const MAX_REQUEST = 12000;      // bytes; the form sends at most 6000 characters of body (FEEDBACK_MAX) plus a title of 140
export const MAX_TITLE = 140, MAX_BODY = 6000;
export const DAILY_MAX = 30;           // issues a day from the form, all senders together; beyond it the GitHub link of the panel still works
const ZW = "​";                   // a zero-width space after the sign breaks the reference; the text stays readable

const cors = (o) => ({ "access-control-allow-origin": o, "access-control-allow-methods": "POST, OPTIONS", "access-control-allow-headers": "content-type", vary: "origin" });
const ok = (o) => ORIGINS.some((a) => o === a || o.startsWith(a + ":"));
const reply = (o, status, obj) => new Response(JSON.stringify(obj), { status, headers: { "content-type": "application/json", ...(ok(o) ? cors(o) : {}) } });

/** Control characters out (tab and newlines stay); `@` before a name, `#` before a number and `http(s)://` broken. */
export const defang = (s) => s
  .replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/g, "")
  .replace(/@(?=[A-Za-z0-9_-])/g, "@" + ZW)
  .replace(/#(?=\d)/g, "#" + ZW)
  .replace(/https?:\/\//gi, (m) => m.replace("//", "/" + ZW + "/"));

/** The rate key of the sender: the IPv4 address, or the /64 of an IPv6 one (a single host usually holds a whole /64). */
export function ipKey(ip) {
  if (!ip) return "none";
  if (!ip.includes(":")) return ip;
  const [head, tail = ""] = ip.toLowerCase().split("::");
  const h = head ? head.split(":") : [], t = tail ? tail.split(":") : [];
  const full = ip.includes("::") ? [...h, ...Array(Math.max(0, 8 - h.length - t.length)).fill("0"), ...t] : h;
  return full.slice(0, 4).map((x) => x.replace(/^0+(?=.)/, "")).join(":") + "::/64";
}

/** The daily count, one instance for the whole Worker: a request is one more issue today, refused (429) at `?max=`. */
export class DailyCap {
  constructor(state) { this.storage = state.storage; }
  async fetch(req) {
    const max = Number(new URL(req.url).searchParams.get("max")) || 0, day = new Date().toISOString().slice(0, 10);
    const c = (await this.storage.get("c")) || { day, n: 0 };
    if (c.day !== day) { c.day = day; c.n = 0; }
    if (c.n >= max) return new Response("full", { status: 429 });
    c.n += 1;
    await this.storage.put("c", c);
    return new Response("ok");
  }
}

/** One more issue today, or false when the day is full or the counter is missing or unreachable (closed by default, as RATE). */
async function today(env) {
  if (!env.CAP) return false;
  try { return (await env.CAP.get(env.CAP.idFromName("all")).fetch(`https://cap/?max=${DAILY_MAX}`)).ok; } catch (_) { return false; }
}

/** The body as text, read only up to `max` bytes: null when it is longer (a chunked request has no content-length to trust). */
async function readCapped(req, max) {
  if (!req.body) return "";
  const reader = req.body.getReader(), parts = [];
  let n = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    n += value.byteLength;
    if (n > max) { reader.cancel().catch(() => {}); return null; }
    parts.push(value);
  }
  const all = new Uint8Array(n);
  let at = 0;
  for (const p of parts) { all.set(p, at); at += p.byteLength; }
  return new TextDecoder("utf-8", { fatal: true }).decode(all);
}

export default {
  async fetch(req, env) {
    const o = req.headers.get("origin") || "";
    if (req.method === "OPTIONS") return new Response(null, { status: ok(o) ? 204 : 403, headers: ok(o) ? cors(o) : {} });
    if (req.method !== "POST" || !ok(o)) return reply(o, 403, { error: "forbidden" });
    if (!(req.headers.get("content-type") || "").toLowerCase().startsWith("application/json")) return reply(o, 415, { error: "json only" });
    if (+(req.headers.get("content-length") || 0) > MAX_REQUEST) return reply(o, 413, { error: "too large" });
    if (!env.RATE || !(await env.RATE.limit({ key: ipKey(req.headers.get("cf-connecting-ip")) })).success) return reply(o, 429, { error: "slow down" });
    if (!env.RATE_ALL || !(await env.RATE_ALL.limit({ key: "all" })).success) return reply(o, 429, { error: "slow down" });
    let text;
    try { text = await readCapped(req, MAX_REQUEST); } catch (_) { return reply(o, 400, { error: "bad body" }); }
    if (text === null) return reply(o, 413, { error: "too large" });
    let j;
    try { j = JSON.parse(text); } catch (_) { return reply(o, 400, { error: "bad json" }); }
    if (!j || typeof j !== "object" || Array.isArray(j) || Object.keys(j).some((k) => !["kind", "title", "body"].includes(k))) return reply(o, 400, { error: "bad request" });
    const kind = LABEL[j.kind];
    const title = typeof j.title === "string" ? defang(j.title).replace(/\s+/g, " ").trim().slice(0, MAX_TITLE) : "";
    const body = typeof j.body === "string" ? defang(j.body).slice(0, MAX_BODY) : "";
    if (!kind || !title || !body.trim()) return reply(o, 400, { error: "bad request" });
    if (!(await today(env))) return reply(o, 429, { error: "daily limit" });
    let r;
    try {
      const token = await bearer(env);
      if (!token) return reply(o, 502, { error: "github refused" });
      r = await fetch(`https://api.github.com/repos/${REPO}/issues`, {
        method: "POST",
        headers: { authorization: `Bearer ${token}`, "user-agent": "mzlab-feedback", accept: "application/vnd.github+json", "content-type": "application/json" },
        body: JSON.stringify({ title, body: body + "\n\n_Sent from the form, no account._", labels: [kind, "from-form"] }),
      });
    } catch (_) { return reply(o, 502, { error: "github unreachable" }); }
    if (!r.ok) return reply(o, 502, { error: "github refused" });
    const i = await r.json();
    return reply(o, 201, { number: i.number, url: i.html_url });
  },
};
