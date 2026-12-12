// Cloudflare Worker «mzlab-feedback»: one JSON POST {kind, title, body} of the report panel (mzlab/web/bug-report.js) -> one labelled issue of
// Freeesta/mzlab. Secret GITHUB_TOKEN (fine-grained, Issues: write, this repo only); binding RATE (wrangler.toml). Stores and logs nothing.
// Origin is only a browser courtesy (any script forges it): the per-IP rate limit is what stops spam. The text is defanged so an issue
// cannot notify a person (@name), link another issue (#123) or carry a live link; GitHub's error text is never echoed.
const REPO = "Freeesta/mzlab";
const ORIGINS = ["https://freeesta.github.io", "http://127.0.0.1", "http://localhost"];
const LABEL = { bug: "bug", suggestion: "suggestion" };
export const MAX_REQUEST = 12000;      // bytes; the form sends at most 6000 characters of body (FEEDBACK_MAX) plus a title of 140
export const MAX_TITLE = 140, MAX_BODY = 6000;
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
    if (!env.RATE || !(await env.RATE.limit({ key: req.headers.get("cf-connecting-ip") || "none" })).success) return reply(o, 429, { error: "slow down" });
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
    let r;
    try {
      r = await fetch(`https://api.github.com/repos/${REPO}/issues`, {
        method: "POST",
        headers: { authorization: `Bearer ${env.GITHUB_TOKEN}`, "user-agent": "mzlab-feedback", accept: "application/vnd.github+json", "content-type": "application/json" },
        body: JSON.stringify({ title, body: body + "\n\n_Sent from the form, no account._", labels: [kind, "from-form"] }),
      });
    } catch (_) { return reply(o, 502, { error: "github unreachable" }); }
    if (!r.ok) return reply(o, 502, { error: "github refused" });
    const i = await r.json();
    return reply(o, 201, { number: i.number, url: i.html_url });
  },
};
