"""Every Rust CSV/TSV writer guards its text cells against spreadsheet formulas (crates/mzlab-core/src/csv_safe.rs, issue #4920).
A source file that doubles quotes (a CSV writer) must use `csv_safe`; PENDING lists the writers not yet routed through it. The list only shrinks:
a new writer fails here, and a pending file that adopts the helper must leave the list."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PENDING = {
    "crates/mzlab-cli/src/raw_scan_cmd.rs",
    "crates/mzlab-cli/src/table_compare_cmd.rs",
    "crates/mzlab-core/src/isofit_table.rs",
    "crates/mzlab-core/src/manint.rs",
    "crates/mzlab-core/src/molecules/csv.rs",
    "crates/mzlab-core/src/samples/carryover.rs",
    "crates/mzlab-core/src/specdeconv.rs",
    "crates/mzlab-feat/src/attributio/export/cells.rs",
    "crates/mzlab-feat/src/attributio/frame.rs",
    "crates/mzlab-feat/src/attributio/reglists/schema.rs",
    "crates/mzlab-feat/src/attributio/table.rs",
    "crates/mzlab-feat/src/chem/moiety.rs",
    "crates/mzlab-feat/src/flow_export_annot.rs",
    "crates/mzlab-feat/src/hypo/biot.rs",
    "crates/mzlab-feat/src/hypo/ecosar_io.rs",
    "crates/mzlab-feat/src/lists/route.rs",
    "crates/mzlab-feat/src/polarity_pair/report.rs",
    "crates/mzlab-feat/src/quant_targets/text.rs",
    "crates/mzlab-feat/src/transitions/route.rs",
    "crates/mzlab-feat/src/transitions/table.rs",
    "crates/mzlab-feat/src/transitions/text.rs",
    "crates/mzlab-feat/src/uv_text.rs",
    "crates/mzlab-ops/src/run/table/quant.rs",
}


def quoting_files():
    """Rust files that double quotes the CSV way: `.replace('"', "\"\"")`."""
    out = set()
    for f in (ROOT / "crates").glob("*/src/**/*.rs"):
        if not f.name.endswith("tests.rs") and ".replace('\"', \"\\\"\\\"\")" in f.read_text(encoding="utf-8"):
            out.add(f.relative_to(ROOT).as_posix())
    return out


def test_every_csv_writer_uses_the_formula_guard():
    unguarded = {f for f in quoting_files() if "csv_safe" not in (ROOT / f).read_text(encoding="utf-8")}
    assert unguarded <= PENDING, sorted(unguarded - PENDING)
    assert not (PENDING - unguarded), f"now guarded, remove from PENDING: {sorted(PENDING - unguarded)}"
