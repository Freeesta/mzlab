// Cloudflare Worker «mzlab-feedback»: turns one JSON POST from the mzLab report panel into a labelled issue of Freeesta/mzlab.
// Accepts only kind, title, body (plain text); stores nothing, logs nothing. Secret: GITHUB_TOKEN (fine-grained, Issues: write on mzlab only).
const REPO = "Freeesta/mzlab";
const ORIGINS = ["https://freeesta.github.io", "http://127.0.0.1", "http://localhost"];
const LABEL = { bug: "bug", suggestion: "suggestion" };
const cors = (o) => ({ "access-control-allow-origin": o, "access-control-allow-methods": "POST, OPTIONS", "access-control-allow-headers": "content-type", vary: "origin" });
const ok = (o) => ORIGINS.some((a) => o === a || o.startsWith(a + ":"));
const reply = (o, status, obj) => new Response(JSON.stringify(obj), { status, headers: { "content-type": "application/json", ...cors(o) } });

export default {
  async fetch(req, env) {
    const o = req.headers.get("origin") || "";
    if (req.method === "OPTIONS") return new Response(null, { status: ok(o) ? 204 : 403, headers: ok(o) ? cors(o) : {} });
    if (req.method !== "POST" || !ok(o)) return reply(o, 403, { error: "forbidden" });
    let j;
    try { j = await req.json(); } catch (_) { return reply(o, 400, { error: "bad json" }); }
    const kind = LABEL[j.kind], title = typeof j.title === "string" ? j.title.trim().slice(0, 140) : "", body = typeof j.body === "string" ? j.body.slice(0, 6000) : "";
    if (!kind || !title || !body.trim() || Object.keys(j).some((k) => !["kind", "title", "body"].includes(k))) return reply(o, 400, { error: "bad request" });
    const r = await fetch(`https://api.github.com/repos/${REPO}/issues`, {
      method: "POST",
      headers: { authorization: `Bearer ${env.GITHUB_TOKEN}`, "user-agent": "mzlab-feedback", accept: "application/vnd.github+json", "content-type": "application/json" },
      body: JSON.stringify({ title, body: body + "\n\n_Sent from the form, no account._", labels: [kind, "from-form"] }),
    });
    if (!r.ok) return reply(o, 502, { error: "github refused" });
    const i = await r.json();
    return reply(o, 201, { number: i.number, url: i.html_url });
  },
};
