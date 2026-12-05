// @ts-strict
// The role words of a lab (`sample table --role dark=dc,dk`) in the worker of the engine (rust-worker.js, op "lr_samples" with cop "model" and a `roles`
// key): the .wasm `rolewords` of wasm-feat/manifest.json (crates/mzlab-rolewords-wasm) is fetched on the first such request; `rotte` serves the other
// samples ops and stays as it is. Same bytes as the app (`model_route`) and the CLI.

import { load } from "./rust-msngrafo.js";

/** @param {string} body  `{"roles":{ROLE:[WORDS]}, "model"?, "files"|"samples"}` */
export async function roleWords(body) {
  return (await load("rolewords")).samples_model(body);
}

/** Whether a samples request goes to `rolewords`: the `model` op with a `roles` key. @param {string} cop @param {string} body */
export const hasRoles = (cop, body) => cop === "model" && /"roles"\s*:/.test(body);
