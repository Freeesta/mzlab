# Third-party code shipped with mzLab (works offline)

- `ketcher/` : Ketcher 3.18.0 (EPAM Systems), Apache-2.0, standalone build (Indigo in WebAssembly, no server).
  Built from the npm packages ketcher-react, ketcher-core and ketcher-standalone with Vite; React 18 (MIT) is bundled.
  Source: https://github.com/epam/ketcher  License: ketcher/LICENSE.txt
- `openchemlib.js` : OpenChemLib JS 9.25.1 (Zakodium / Actelion), BSD-3-Clause. Used for formula and exact mass
  of the structures drawn in Ketcher. Source: https://github.com/cheminfo/openchemlib-js  License: openchemlib.LICENSE
  Built by `tools/libro/editor/build.mjs` (esbuild); licences: `libro/LICENSE-milkdown.txt`, `libro/LICENSE-katex.txt`. Contains no text of the Libro.
