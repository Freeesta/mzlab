// Desktop quit with a job running (mzlab/web/quit-jobs.js) with a fake Tauri: «Keep working» does nothing, «Quit» lets the exit through and closes the window,
// a second event while the question is open is ignored. See tests/test_quit_jobs.py.
const calls = [], listeners = {};
globalThis.window = {};
const tau = {
  core: { invoke: async c => { calls.push(c); } },
  window: { getCurrentWindow: () => ({ close: async () => { calls.push("close"); } }) },
  event: { listen: (n, f) => { listeners[n] = f; } },
};
const Q = await import("../mzlab/web/quit-jobs.js");
let answer = false, asked = [], release = null;
Q.mount(tau, what => { asked.push(what); return release ? new Promise(r => { release = r; }) : Promise.resolve(answer); });
const out = {};
await listeners["quit-jobs"]({ payload: { what: "2 conversions" } });                      // keep working
out.keep = [calls.slice(), asked.slice()]; calls.length = 0;
answer = true; await listeners["quit-jobs"]({ payload: { what: "1 flow run" } });          // quit
out.quit = [calls.slice(), asked.slice()]; calls.length = 0;
release = () => {}; const first = listeners["quit-jobs"]({ payload: { what: "x" } });      // the box is open ...
await listeners["quit-jobs"]({ payload: { what: "y" } });                                  // ... a second event does nothing
release(true); await first;
out.once = asked.length;
console.log(JSON.stringify(out));
process.exit(0);
