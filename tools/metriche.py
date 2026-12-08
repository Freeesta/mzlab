#!/usr/bin/env python3
"""Metrics of every main commit, to see whether the project improves over time (docs/agenti/metrics.md). Standard library only.

    python3 tools/metriche.py --record --site SITE --data-dir DIR [--sha SHA] [--ci]   # measure and append one line to DIR/metriche-YYYY-MM.jsonl
    python3 tools/metriche.py --add nome=valore ... --data-dir DIR [--sha SHA]       # hand-measured numbers (private-data benches) for a commit
    python3 tools/metriche.py --bench FILE.json ...                                    # synthetic bench numbers {name: number} with --record/--add
    python3 tools/metriche.py --copilot [--days N] --data-dir DIR                          # Copilot and chat PR rows (tools/metrics_copilot.py)
    python3 tools/metriche.py --report [--data-dir DIR] [--html FILE]                    # trend table and HTML page (tools/metrics_trend.py)

A line is `{v, sha, ts, part, ...}`; a commit may have several lines (parts `site`, `ci`, `manual`) and readers merge them by sha
(`read_commit`). Lines are only appended; the data live on the branch `stat-ci`, never in main. The report is tools/metrics_trend.py."""
from __future__ import annotations

import argparse
import glob
import gzip
import json
import os
import re
import shutil
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
import js_min  # noqa: E402
VERSION = 1   # field `v`; bump when a field changes meaning
STEM = "metriche"


def comprimi(data: bytes) -> dict:
    """Raw, gzip -9 and brotli -q 11 sizes; brotli only if the `brotli` tool is installed (CI runners have it), else None."""
    out = {"raw": len(data), "gz": len(gzip.compress(data, 9, mtime=0)), "br": None}
    exe = shutil.which("brotli")
    if exe:
        r = subprocess.run([exe, "-c", "-q", "11"], input=data, capture_output=True)
        if r.returncode == 0:
            out["br"] = len(r.stdout)
    return out


def measure_wasm(site: Path) -> dict:
    """Every built .wasm: raw/gz/br next to its cap and the headroom in bytes and %. Caps come from tools/ci_wasm_dimensioni.py."""
    import ci_wasm_dimensioni as dim
    out = {}
    for nome, m in dim.misura(site).items():
        c = comprimi((site / nome).read_bytes())
        cap = m["tetto"]
        c.update({"cap": cap, "head_b": cap - m["byte"] if cap else None, "head_pct": round(100 * (1 - m["byte"] / cap), 2) if cap else None})
        out[nome] = c
    return out


def measure_startup(radice: Path = ROOT) -> dict:
    """Bytes served of the start-up scripts (list `L` of mzlab/web/carica.js, shrunk as the site ships them) against MAX_TOTAL of tests/test_peso_avvio.py."""
    web = radice / "mzlab" / "web"
    body = re.search(r"var L = \[(.*?)\];", (web / "carica.js").read_text(encoding="utf-8"), re.S).group(1)
    names = [n[2:] if n.startswith("m:") else n for n in re.findall(r'"([^"]+)"', body)]
    raw = gz = 0
    for n in names:
        data = js_min.minify((web / n).read_text(encoding="utf-8")).encode()     # the bytes served (tools/build_site.py shrinks the scripts)
        raw += len(data)
        gz += len(gzip.compress(data, 9, mtime=0))
    cap = int(re.search(r"^MAX_TOTAL\s*=\s*([\d_]+)", (radice / "tests" / "test_peso_avvio.py").read_text(encoding="utf-8"), re.M).group(1).replace("_", ""))
    return {"files": len(names), "raw": raw, "gz": gz, "cap": cap, "head_b": cap - raw, "head_pct": round(100 * (1 - raw / cap), 2)}


def count_tests(radice: Path = ROOT) -> dict:
    """Test counts by reading the sources (no build, no run): pytest `def test_` (a parametrised test counts once), Rust `#[test]`, e2e scripts."""
    def count(rx, files):
        return sum(len(re.findall(rx, f.read_text(encoding="utf-8", errors="replace"), re.M)) for f in files)
    return {"pytest": count(r"^\s*(?:async )?def test_", sorted((radice / "tests").rglob("test_*.py"))),
            "cargo": count(r"#\[(?:tokio::)?test\b", sorted((radice / "crates").rglob("*.rs"))),
            "e2e": len(list((radice / "tests_e2e").glob("e2e*.py")))}


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


def load_bench(path: str | None, extra: list[str]) -> dict:
    """Numbers from a JSON `{name: number}` file and from `name=value` pairs; anything else is refused."""
    out = {}
    if path:
        for k, v in json.loads(Path(path).read_text(encoding="utf-8")).items():
            out[k] = float(v)
    for par in extra:
        k, _, v = par.partition("=")
        if not k or not _:
            raise SystemExit(f"--add wants name=value, got {par!r}")
        out[k] = float(v)
    return out


def riga(part: str, sha: str, ts: str, **sections) -> dict:
    return {"v": VERSION, "sha": sha, "ts": ts, "part": part, "recorded": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), **sections}


def file_active(data: str, ora: datetime | None = None, stem: str = STEM) -> str:
    return f"{data}/{stem}-{(ora or datetime.now(timezone.utc)).strftime('%Y-%m')}.jsonl"


def copilot_rows(data: str) -> list[dict]:
    """Rows of the Copilot section (one per PR, the latest line of a PR wins when the report reads them)."""
    return read_rows(data, "copilot")


def record_copilot(data: str, api, giorni: int = 14, root: Path = ROOT, now: datetime | None = None) -> int:
    """Append a row for every PR closed in the last `giorni` days that has none yet (Copilot PRs and our chat PRs, the baseline)."""
    import metrics_copilot as mcp
    now = now or datetime.now(timezone.utc)
    known = {r["pr"]: r for r in copilot_rows(data)}
    wf = mcp.secret_workflows(root)
    righe = [r for n in mcp.recent_closed(api, now - timedelta(days=giorni), known) if (r := mcp.pr_row(n, api, wf, now))]
    os.makedirs(data, exist_ok=True)
    with open(file_active(data, now, "copilot"), "a", encoding="utf-8") as f:
        for r in righe:
            f.write(json.dumps({**r, "recorded": now.strftime("%Y-%m-%dT%H:%M:%SZ")}, ensure_ascii=False, separators=(",", ":")) + "\n")
    return len(righe)


def enqueue(righe: list[dict], data: str) -> int:
    """Append lines to this month's file; a (sha, part) that is already there with the same content is skipped."""
    os.makedirs(data, exist_ok=True)
    seen = {(r["sha"], r["part"], json.dumps({k: v for k, v in r.items() if k != "recorded"}, sort_keys=True)) for r in read_rows(data)}
    new = [r for r in righe if (r["sha"], r["part"], json.dumps({k: v for k, v in r.items() if k != "recorded"}, sort_keys=True)) not in seen]
    with open(file_active(data), "a", encoding="utf-8") as f:
        for r in new:
            f.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")
    return len(new)


def read_rows(data: str, stem: str = STEM) -> list[dict]:
    out = []
    for p in sorted(glob.glob(f"{data}/{stem}-????-??.jsonl")):
        with open(p, encoding="utf-8") as f:
            out += [json.loads(r) for r in f if r.strip()]
    return out


def read_commit(data: str) -> list[dict]:
    """One merged record per commit, oldest first: the parts are merged section by section, the latest line wins."""
    per_sha: dict[str, dict] = {}
    for r in sorted(read_rows(data), key=lambda r: r.get("recorded", "")):
        m = per_sha.setdefault(r["sha"], {"sha": r["sha"], "ts": r["ts"]})
        for k, v in r.items():
            if k in ("v", "sha", "ts", "part", "recorded"):
                continue
            if isinstance(v, dict) and isinstance(m.get(k), dict) and k in ("bench", "manual"):
                m[k] = {**m[k], **v}
            else:
                m[k] = v
    return sorted(per_sha.values(), key=lambda m: m["ts"])


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--record", action="store_true", help="measure the commit and append the lines")
    ap.add_argument("--add", nargs="+", metavar="NAME=VALUE", help="hand-measured numbers (e.g. bench_map on hrc) for the commit")
    ap.add_argument("--bench", metavar="FILE", help="JSON {name: number} of synthetic bench results")
    ap.add_argument("--site", help="built site directory (static/ with the .wasm files)")
    ap.add_argument("--ci", action="store_true", help="also read the CI facts of the commit from the GitHub API")
    ap.add_argument("--copilot", action="store_true", help="record the PRs closed in the last --days days (Copilot and our chat PRs) from the GitHub API")
    ap.add_argument("--days", type=int, default=14, help="with --copilot: how far back to look")
    ap.add_argument("--report", action="store_true", help="print the trend table (better/worse than 7 and 30 days ago)")
    ap.add_argument("--html", metavar="FILE", help="with --report: also write a self-contained HTML page with sparklines")
    ap.add_argument("--sha", help="commit (default HEAD)")
    ap.add_argument("--data-dir", default="metriche", help="directory with the monthly files (the worktree of stat-ci)")
    a = ap.parse_args(argv)
    if a.report:
        import metrics_trend as t
        rows = t.analyse(read_commit(a.data_dir))
        print(t.text_report(rows))
        import metrics_copilot as mcp
        print("\n" + mcp.summary(copilot_rows(a.data_dir)))
        if a.html:
            Path(a.html).write_text(t.html_report(rows, datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")), encoding="utf-8")
        return 0
    if a.copilot:
        from ci_metrics import api_get
        print(f"{record_copilot(a.data_dir, api_get, a.days)} PR row(s) appended")
        return 0
    sha = git("rev-parse", a.sha or "HEAD")
    # commit time in UTC, so lines sort correctly whatever the committer's offset
    ts = datetime.fromisoformat(git("show", "-s", "--format=%cI", sha)).astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    righe = []
    if a.record:
        sections = {"startup": measure_startup(), "tests": count_tests()}
        if a.site:
            sections["wasm"] = measure_wasm(Path(a.site))
        if a.bench:
            sections["bench"] = load_bench(a.bench, [])
        righe.append(riga("site", sha, ts, **sections))
        if a.ci:
            import metrics_ci
            from ci_metrics import api_get
            righe.append(riga("ci", sha, ts, ci=metrics_ci.facts(sha, git("show", "-s", "--format=%s", sha), api_get)))
    if a.add:
        righe.append(riga("manual", sha, ts, manual=load_bench(None, a.add)))
    if not righe:
        ap.error("nothing to do: use --record or --add")
    print(f"{enqueue(righe, a.data_dir)} line(s) appended for {sha[:10]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
