"""The command lines of docs/users/tutorial-mrm.md run, on the example files, and give the numbers the page promises."""
import csv
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests"))
import cargo_util as cu  # noqa: E402

PAGE = ROOT / "docs" / "users" / "tutorial-mrm.md"
EX = ROOT / "mzlab" / "web" / "esempi"


def _commands():
    """Every line of a fenced block of the page that runs mzlab-cli, or writes the window file."""
    out = []
    for block in re.findall(r"```\n(.*?)```", PAGE.read_text(encoding="utf-8"), re.S):
        out += [ln.strip() for ln in block.splitlines() if ln.strip().startswith(("mzlab-cli", "echo "))]
    return out


def test_the_commands_of_the_tutorial_run_on_the_example_files(tmp_path):
    cmds = _commands()
    assert len(cmds) == 4
    for f in EX.glob("MRM-*.mzML"):
        shutil.copy(f, tmp_path / f.name)
    bindir = tmp_path / "bin"
    bindir.mkdir()
    shutil.copy(cu.cli_bin(), bindir / ("mzlab-cli" + Path(cu.cli_bin()).suffix))
    env = {**os.environ, "PATH": f"{bindir}{os.pathsep}{os.environ['PATH']}"}
    for c in cmds:
        m = re.fullmatch(r"echo '(.*)' > (\S+)", c)
        if m:      # cmd.exe keeps the single quotes of `echo '...'`: write the file the line writes, the same on every system
            (tmp_path / m.group(2)).write_text(m.group(1) + "\n", encoding="utf-8")
            continue
        r = subprocess.run(c, shell=True, cwd=tmp_path, capture_output=True, text=True, env=env)
        assert r.returncode == 0, f"{c}\n{r.stderr}"
    rows = list(csv.DictReader((tmp_path / "areas.csv").open(encoding="utf-8")))
    assert [r["sample"] for r in rows] == [f"MRM-Std-{c}ppm" for c in ("0.6", "2.4", "7.2", "18")]
    areas = [float(r["area"]) for r in rows]
    assert areas == sorted(areas)   # a calibration line: the area rises with the concentration
    assert all(14.2 < float(r["apex_rt_min"]) < 14.55 for r in rows)
