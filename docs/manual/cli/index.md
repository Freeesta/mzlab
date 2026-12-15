# mzlab-cli

`mzlab-cli` runs every function of mzLab from a terminal, with the same engine and the same results as the site and the app. It is made for scripts and for AI agents as much as for people.

Download it from the [latest release](https://github.com/mzCommons/mzlab/releases/latest) (`mzlab-cli-<system>`). The desktop app carries the same program: `mzlab cli <command>` runs it with no window.

## The contract

- `--json` prints a JSON document with stable keys; each kind of document names its schema (`trace/1`, `spectrum/1`, `mzml-validation/1` and so on).
- Data go to stdout; progress and errors go to stderr.
- Exit codes are distinct and documented (table below).
- `--dry-run` or a check mode exists where a command would write something.
- `mzlab-cli commands --json` lists every command with its flags, types and examples.
- `--cache DIR` keeps the indexes of large files between runs.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | ok |
| 1 | data error; partial output |
| 2 | usage |
| 3 | plan, schema or integrity |
| 4 | input missing or unreadable |
| 5 | selector not found (sample, scan, id) |
| 6 | output write or external source failure |
| 7 | internal error (a bug: please report it) |
| 8 | input still being written |
| 9 | time limit |

## Command families

| Family | Examples | What for |
|---|---|---|
| `file` | `info`, `convert`, `validate`, `channels`, `method` | open, describe, convert and check files |
| `trace` | `chrom`, `xic`, `background` | chromatograms, XICs, background removal |
| `spectrum` | `get`, `list`, `compare`, `export` | spectra and their comparison |
| `peak` | `auto`, `auto-lr`, `area`, `noise`, `table` | integration and S/N |
| `features` | | feature tables over a series of files |
| `table`, `quant` | `compare`, `kinetics`, `quant targets` | work on feature tables, target lists |
| `ion` | `mz`, `pattern`, `formula`, `match`, `elements` | masses, isotope patterns, formulas |
| `msn` | `graph`, `lib search`, `rules` | MSn trees and libraries |
| `mol` | `check`, `label`, `draw`, `search` | structures |
| `sample` | `list`, `table`, `import` | sample names, roles and groups |
| `mcp` | | serve the commands to AI assistants |

Every command has `--help` with its flags, its output and its exit codes. The [command reference](reference.md) lists them all, one page per family.

## Examples

```
mzlab-cli file info run.mzML --json
mzlab-cli trace xic run.mzML --mz 301.1410 --ppm 5 --format csv > xic.csv
mzlab-cli ion pattern C15H10O5 "[M+H]+"
mzlab-cli file validate converted.mzML
```

The m/z and formula above are invented for the example.

## Citation

`mzlab-cli --version` and `--help` print the citation of mzLab. Please [cite it](../about/cite.md) when you use it in a publication.
