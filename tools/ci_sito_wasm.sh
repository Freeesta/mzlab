#!/usr/bin/env bash
# CI (test.yml): the site of the browser round from the .wasm folders that the `browser-site` job built (artifact `site-wasm`), so a shard does not build them again.
# Same steps as tools/prepara_sito.py around its cargo builds: build_site.py, the .wasm folders, build_site.py --build-json; then it checks that
# tools/prepara_sito.py (run again by tools/verifica.py) finds site/ up to date. Usage: tools/ci_sito_wasm.sh <folder of the artifact>
set -eu
python3 tools/build_site.py
cp -R "$1"/. site/static/
python3 tools/build_site.py --build-json
python3 -c 'import sys; sys.path.insert(0, "tools"); import prepara_sito; sys.exit(0 if prepara_sito.up_to_date() else "site/ is not up to date after the .wasm of browser-site")'
