// The GitHub identity of the report Worker (SEC-FEEDBACK-BOT): with the secrets APP_ID, APP_INSTALLATION_ID and APP_PRIVATE_KEY (the .pem
// GitHub gives for a GitHub App, PKCS#1 or PKCS#8) issues are opened by the App (`<app>[bot]`), not by a person; without them, GITHUB_TOKEN
// as before. The App token lives one hour: it is kept in memory and asked again 5 minutes before it ends. Nothing is stored or logged.

const API = "https://api.github.com";
const b64url = (bytes) => btoa(String.fromCharCode(...new Uint8Array(bytes))).replace(/=+$/, "").replace(/\+/g, "-").replace(/\//g, "_");
const text64 = (s) => b64url(new TextEncoder().encode(s));

/** DER length bytes of `n`. */
const derLen = (n) => (n < 0x80 ? [n] : n < 0x100 ? [0x81, n] : n < 0x10000 ? [0x82, n >> 8, n & 255] : [0x83, n >> 16, (n >> 8) & 255, n & 255]);

/** PKCS#8 DER of the key in `pem`: PKCS#1 (`BEGIN RSA PRIVATE KEY`, as GitHub downloads it) is wrapped, PKCS#8 is taken as it is. */
export function pkcs8(pem) {
  const body = pem.replace(/-----[^-]+-----/g, "").replace(/\s+/g, "");
  const der = Uint8Array.from(atob(body), (c) => c.charCodeAt(0));
  if (!/BEGIN RSA PRIVATE KEY/.test(pem)) return der;
  const alg = [0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00];
  const octet = [0x04, ...derLen(der.length)];
  const inner = 3 + alg.length + octet.length + der.length;
  return Uint8Array.from([0x30, ...derLen(inner), 0x02, 0x01, 0x00, ...alg, ...octet, ...der]);
}

/** The JWT that asks GitHub for an installation token: RS256, issued 60 s in the past (clock drift), valid 9 minutes. */
export async function appJwt(appId, pem, now = Math.floor(Date.now() / 1000)) {
  const key = await crypto.subtle.importKey("pkcs8", pkcs8(pem), { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" }, false, ["sign"]);
  const head = text64(JSON.stringify({ alg: "RS256", typ: "JWT" })), claims = text64(JSON.stringify({ iat: now - 60, exp: now + 540, iss: String(appId) }));
  const sig = await crypto.subtle.sign("RSASSA-PKCS1-v1_5", key, new TextEncoder().encode(`${head}.${claims}`));
  return `${head}.${claims}.${b64url(sig)}`;
}

let cached = { token: "", until: 0 };

/** Tests only: forget the token kept in memory. */
export const forget = () => { cached = { token: "", until: 0 }; };

/** The bearer token for the issue: the App's installation token when the App secrets are set, else GITHUB_TOKEN; "" when GitHub refused. */
export async function bearer(env, now = Date.now()) {
  if (!(env.APP_ID && env.APP_INSTALLATION_ID && env.APP_PRIVATE_KEY)) return env.GITHUB_TOKEN || "";
  if (cached.token && now < cached.until) return cached.token;
  const jwt = await appJwt(env.APP_ID, env.APP_PRIVATE_KEY, Math.floor(now / 1000));
  const r = await fetch(`${API}/app/installations/${encodeURIComponent(env.APP_INSTALLATION_ID)}/access_tokens`, {
    method: "POST",
    headers: { authorization: `Bearer ${jwt}`, "user-agent": "mzlab-feedback", accept: "application/vnd.github+json" },
    // only what an issue needs, only on this repository, whatever else the installation was given
    body: JSON.stringify({ repositories: ["mzlab"], permissions: { issues: "write" } }),
  });
  if (!r.ok) return "";
  const j = await r.json();
  const end = Date.parse(j.expires_at) || now + 3600e3;
  cached = { token: j.token || "", until: end - 300e3 };
  return cached.token;
}
