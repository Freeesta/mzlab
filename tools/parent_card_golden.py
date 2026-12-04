"""Writes tests/dati/parent_card.json: the `parent/1` card of a few synthetic structures, from the CLI (`mzlab-cli mol parent`), as the golden bytes that
the engine, the CLI, the app route and the molkit `.wasm` are all tested against.

    python3 tools/parent_card_golden.py            # needs target/debug/mzlab-cli (cargo build -p mzlab-cli)

Each case has the engine `request`, the `cli` arguments that make the same request (the reference MS2 file of a case is `ms2_bytes` written to
`ms2_name` by the test) and the expected `parent` text. Inputs are small generic molecules; no lab data.
"""
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target" / "debug" / "mzlab-cli"
MS2_NAME, MS2_BYTES = "ref_ms2.mzML", "stand-in for a reference MS2 file\n"


def molfile(smiles: str) -> str:
    return subprocess.run([CLI, "mol", "draw", "smiles:" + smiles, "--format", "molfile"], capture_output=True, encoding="utf-8", check=True).stdout


CASES = [
    {"name": "phenol_chloro", "request": {"spec": "smiles:Oc1ccc(Cl)cc1"}, "cli": ["smiles:Oc1ccc(Cl)cc1"]},
    {"name": "tertiary_amine", "request": {"spec": "smiles:CCN(CC)CC"}, "cli": ["smiles:CCN(CC)CC"]},
    {"name": "carboxylic_acid_chloro", "request": {"spec": "smiles:O=C(O)c1ccccc1Cl"}, "cli": ["smiles:O=C(O)c1ccccc1Cl"]},
    {"name": "amino_acid", "request": {"spec": "smiles:NCC(=O)O"}, "cli": ["smiles:NCC(=O)O"]},
    {"name": "quaternary_ion", "request": {"spec": "smiles:C[N+](C)(C)C"}, "cli": ["smiles:C[N+](C)(C)C"]},
    {"name": "inchi_text", "request": {"spec": "InChI=1S/C6H5ClO/c7-5-1-3-6(8)4-2-5/h1-4,8H"}, "cli": ["InChI=1S/C6H5ClO/c7-5-1-3-6(8)4-2-5/h1-4,8H"]},
    {"name": "inchi_anion", "request": {"spec": "InChI=1S/C7H6O2/c8-7(9)6-4-2-1-3-5-6/h1-5H,(H,8,9)/p-1"}, "cli": ["InChI=1S/C7H6O2/c8-7(9)6-4-2-1-3-5-6/h1-5H,(H,8,9)/p-1"]},
    {"name": "molfile", "request": {"spec": "molfile:" + molfile("OC(=O)CCN")}, "cli": ["molfile:" + molfile("OC(=O)CCN")]},
    {
        "name": "adduct_rt_name_ms2",
        "request": {"spec": "smiles:OC(=O)c1ccccc1", "name": "parent P", "adduct": "[M-H]-", "rt": 6.5,
                    "ms2": {"file": MS2_NAME, "sha256": hashlib.sha256(MS2_BYTES.encode()).hexdigest(), "scan": 12}},
        "cli": ["smiles:OC(=O)c1ccccc1", "--set", "name=parent P", "--set", "adduct=[M-H]-", "--set", "rt=6.5", "--scan", "12"],
        "ms2_name": MS2_NAME, "ms2_bytes": MS2_BYTES,
    },
]


def main():
    for c in CASES:
        args = [str(CLI), "mol", "parent", *c["cli"], "--json"]
        with tempfile.TemporaryDirectory() as d:
            if "ms2_name" in c:
                (Path(d) / c["ms2_name"]).write_text(c["ms2_bytes"], encoding="utf-8")
                args += ["--ms2", str(Path(d) / c["ms2_name"])]
            c["parent"] = subprocess.run(args, capture_output=True, encoding="utf-8", check=True).stdout.rstrip("\n")
    out = ROOT / "tests" / "dati" / "parent_card.json"
    out.write_text(json.dumps({"cases": CASES}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {out.relative_to(ROOT)}: {len(CASES)} cases")


if __name__ == "__main__":
    main()
