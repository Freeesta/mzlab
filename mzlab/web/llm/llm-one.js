// @ts-strict
// One call of a role that the user makes with a click, outside a conversation (the structure proposals of a feature card, TP_Mine/lazy/struct-ai.js). The worker
// holds `OneCall` of Rust: it builds the request, keeps the log `llmlog/1` and, in tests, answers from a recording. This file only checks the switch, the consent
// and the key before any byte leaves, sends the request with the client of the page (the key stays in the transport document or in the app) and returns the text.
import { DesktopClient, asError, desktop } from "./llm-clienti.js";
import { readSettings } from "./llm-impostazioni.js";
import { hasConsent } from "./llm-consenso.js";

/** a recording for tests: `MZLAB_LLM_ONE.replay(text, strict)` answers the requests of the next panel opened */
/** @type {{text: string, strict: boolean} | null} */ let recording = null;
/** @type {any} */ (window).MZLAB_LLM_ONE = { replay: (/** @type {string} */ text, strict = false) => { recording = { text, strict }; } };

/** whether the assistant is on: switched on in the settings with a provider and its consent (the profile «research» is checked by the caller) */
export function assistantOn() {
  const s = readSettings();
  return s.on && !!s.provider && hasConsent(s.provider);
}

export class OneRun {
  /** @param {string} role the role of `assist-roles-1.json` */
  constructor(role) {
    this.role = role;
    this.settings = readSettings();
    this.worker = new Worker(new URL("./llm-worker.js", import.meta.url), { type: "module" });
    /** @type {Map<string, {ok: (m: any) => void, no: (e: any) => void}>} */ this.calls = new Map();
    this.n = 0;
    /** tokens [in, out] of the calls of this panel */ this.usage = [0, 0];
    /** @type {any} */ this.client = null;
    this.worker.onmessage = ev => {
      const m = ev.data || {}, c = this.calls.get(m.id);
      if (!c) return;
      this.calls.delete(m.id);
      if (m.ok) c.ok(m); else c.no({ key: m.error_key, params: m.params });
    };
    const rec = recording;
    this.ready = this.rpc({ op: "one.new", provider: this.settings.provider, role, replay: rec ? rec.text : "", strict: rec ? rec.strict : false });
  }
  /** @param {any} msg @returns {Promise<any>} */
  rpc(msg) { return new Promise((ok, no) => { const id = "o" + (++this.n); this.calls.set(id, { ok, no }); this.worker.postMessage({ ...msg, id }); }); }

  /** the checks before any byte leaves, at every click: still on, the consent still stored, a key when the provider needs one, the token limit of the settings @param {any} client */
  async guard(client) {
    const s = readSettings();
    if (!s.on || !s.provider || !hasConsent(s.provider)) throw { key: "err.llm.consent", params: {} };
    if (await client.needsKey(s.provider)) throw { key: "err.llm.key.missing", params: {} };
    if (s.cap > 0 && this.usage[0] + this.usage[1] >= s.cap) throw { key: "err.llm.limit.spend", params: { limit: "tokens" } };
  }

  async getClient() {
    const client = this.client || (this.client = desktop() ? new DesktopClient() : (/** @type {any} */ (window).MZLAB_LLM && /** @type {any} */ (window).MZLAB_LLM.client));
    if (!client) throw { key: "err.llm.network", params: { reason: "settings" } };
    return client;
  }

  /** one click: the request of `input` (the data blocks keyed by source), sent once (or answered by the recording); every event goes into the log. The text of the answer, or a thrown {key, params}
   * @param {object} input @returns {Promise<string>} */
  async call(input) {
    await this.ready;
    const request = (await this.rpc({ op: "one.request", input: JSON.stringify(input) })).request;
    /** @type {any[]} */ const events = [];
    const rep = await this.rpc({ op: "one.replayed" }).catch(e => { events.push({ ev: "error", ...asError(e) }); return { replaying: true, lines: "" }; });
    if (rep.replaying) { for (const l of rep.lines.split("\n")) if (l) events.push(JSON.parse(l)); }
    else {
      try { const client = await this.getClient(); await this.guard(client); await client.sendRaw(this.settings.provider, this.settings.model, request, (/** @type {any} */ e) => { events.push(e); }); }
      catch (e) { const x = asError(e); events.push({ ev: "error", key: x.key, params: x.params }); }
    }
    let body = "";
    /** @type {any} */ let err = null;
    for (const e of events) {
      await this.rpc({ op: "one.event", line: JSON.stringify(e) }).catch(() => undefined);   // the log is a record and never blocks the answer
      if (e.ev === "text_delta") body += e.text || "";
      else if (e.ev === "usage") { this.usage[0] += (e.in || 0) + (e.cache_read || 0); this.usage[1] += e.out || 0; }
      else if (e.ev === "error" && !err) err = { key: e.key, params: e.params || {} };
    }
    if (err) throw err;
    return body;
  }

  /** the log `llmlog/1` of the calls of this panel */
  async log() { return (await this.rpc({ op: "one.log" })).log; }
  stop() { if (this.client && this.client.stop) this.client.stop(); }
  close() { this.worker.terminate(); }
}
