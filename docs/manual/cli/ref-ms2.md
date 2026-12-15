# `ms2`: command reference

Formulas of the peaks of an MS2 spectrum and the losses against a reference.

Generated from `mzlab-cli commands --json ms2`. Every command also has `--json` and `--help`; the [overview](reference.md) lists the families.

## `ms2 annotate`

Formula of each MS2 peak, losses.

```
mzlab-cli ms2 annotate FORMULA --spectrum FILE [--json]
```

| Argument | Kind | Required |
|---|---|---|
| `FORMULA` | value | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--spectrum` | path | JSON {mz, y} |
| `--adduct` | string | adduct, signed shift |
| `--out` | path | output file |

Output: JSON, schema `ms2-annot/1`.

Exit codes: 0 (ok), 2 (usage), 4 (input missing or unreadable), 6 (output write or external source failure).
