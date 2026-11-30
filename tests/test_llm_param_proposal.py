"""`param-proposal/1` of `mzlab-llm`: the schema accepts the shape of docs/agenti/llm-params.md and rejects a proposal without proof or with an unknown field."""
import json
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
V = Draft202012Validator(json.loads((ROOT / "docs/schemi/param-proposal-1.json").read_text()))
ONE = {
    "step": "features.detect@1", "algorithm": "centwave", "name": "peak_width_s", "value": [4.2, 16.8], "rule": "R-width-1",
    "signals": ["fwhm_median_s=8.4"], "confidence": "medium", "range_ok": True, "proof": "inspection:f1:peak_width",
}


def doc(*proposals, **extra):
    return {"schema": "param-proposal/1", "series": "s1", "choices": [{"key": "reference_file", "value": "a.mzML", "reason": "the first file that opened and is not a blank"}], "proposals": list(proposals), "missing": [{"signal": "blank_files", "asks": "Q-blank"}],
            "warnings": ["warn.params.mixed_polarity"], **extra}


def test_valid_document():
    assert not list(V.iter_errors(doc(ONE)))


def test_proposal_without_proof_or_with_unknown_field_is_rejected():
    assert list(V.iter_errors(doc({k: v for k, v in ONE.items() if k != "proof"})))
    assert list(V.iter_errors(doc({**ONE, "free_text": "x"})))
    assert list(V.iter_errors(doc({**ONE, "confidence": "certain"})))


def test_a_choice_needs_its_reason():
    assert list(V.iter_errors(doc(ONE, choices=[{"key": "reference_file", "value": "a.mzML", "reason": ""}])))
    assert list(V.iter_errors(doc(ONE, choices=[{"key": "reference_file", "value": "a.mzML"}])))


def test_the_quoted_estimate_is_optional_and_closed():
    est = {"from": "noise_floor", "value": 118, "unit": "counts", "files": 3, "min": 112, "max": 125, "points": None, "rule": "median over the 3 file(s)"}
    assert not list(V.iter_errors(doc({**ONE, "estimate": est})))
    assert list(V.iter_errors(doc({**ONE, "estimate": {k: v for k, v in est.items() if k != "rule"}})))
    assert list(V.iter_errors(doc({**ONE, "estimate": {**est, "verdict": "ok"}})))


def test_the_estimate_golden_validates():
    prop = json.loads((ROOT / "crates/mzlab-llm/tests/data/proposal_g01_estimate.json").read_text())
    assert not list(V.iter_errors(prop))
    assert any("estimate" in p for p in prop["proposals"])
