# `ms2`: command reference

Formulas of the peaks of an MS2 spectrum and the losses against a reference.

Generated from `mzlab-cli commands --json ms2`. Every command also has `--json` and `--help`; the [overview](reference.md) lists the families.

## `ms2 annotate`

Formula of each MS2 peak, losses.

```
mzlab-cli ms2 annotate (FORMULA --spectrum FILE|- [--adduct A] | --request REQUEST.json) [--out PATH] [--json]
```

| Argument | Kind | Required |
|---|---|---|
| `FORMULA` | value | no |

| Flag | Type | Meaning |
|---|---|---|
| `--spectrum` | path | peaks file, see the command |
| `--adduct` | string | adduct, signed shift |
| `--request` | path | request JSON file |
| `--out` | path | output file |
| `--tol` | string | 10ppm or 0.2da |
| `--unit` | ppm\|mda | label of the concentration |
| `--res` | hr\|lr | hr (default) or lr: the tolerance when --tol is not given |
| `--max` | string | right border, min |
| `--elements` | string | limits on the fragments, `C:1-20,N:0-2,Cl:0` (a fragment never has more atoms than the precursor) |
| `--dbe` | string | DBE window of the fragment ions (-0.5,100) |
| `--ee` | all\|even\|odd | electron parity of the fragments: all (default), even or odd |
| `--sn` | string | a peak under N x the median intensity is noise (0 = off) |
| `--minrel` | string | a peak under P % of the base peak is noise (0 = off) |
| `--ref` | string | reference columns |
| `--ref-formula` | string | the ion formula of the reference when it is a peak (default: its best candidate) |
| `--tag` | string | written back in the answer as a string |

Output: JSON, schema `ms2-annot/1`.

Exit codes: 0 (ok), 2 (usage), 4 (input missing or unreadable), 6 (output write or external source failure).

## `ms2 checks`

Precursor purity, isotope score.

```
mzlab-cli ms2 checks (MZ --ms1 FILE|- [--window LO,HI] [--formula F]... | --request REQUEST.json) [--out PATH] [--json]
```

| Argument | Kind | Required |
|---|---|---|
| `MZ` | value | no |
| `[--formula F]...` | value | no |

| Flag | Type | Meaning |
|---|---|---|
| `--ms1` | path |  |
| `--window` | string |  |
| `--request` | path | request JSON file |
| `--out` | path | output file |
| `--charge` | string | charge of the ions (default 1) |
| `--res` | hr\|lr | hr (default) or lr: the isotope score is only computed for hr |
| `--tag` | string | written back in the answer as a string |

Output: JSON, schema `querychecks/1`.

Exit codes: 0 (ok), 2 (usage), 4 (input missing or unreadable), 6 (output write or external source failure).
