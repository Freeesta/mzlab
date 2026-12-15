# `raw`: command reference

Questions about high-resolution raw data: masses, isotopes, windows.

Generated from `mzlab-cli commands --json raw`. Every command also has `--json` and `--help`; the [overview](reference.md) lists the families.

## `raw info`

Data kind, ion quantum, grid.

```
mzlab-cli raw info FILE... [--sample ID] [--probe N] [--offset-ion MZ[@RT]] [--tic] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--probe` | string | scans read |
| `--offset-ion` | string | known ion for offset |
| `--tic` | bool | TIC |
| `--dry-run` | bool | check only |
| `--out` | path | output file |
| `--scan` | string | scan number |

Output: JSON, schema `raw-info/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `file info`, [`raw cache`](#raw-cache), `trace xic`.

## `raw cache`

Build or check the index cache.

```
mzlab-cli raw cache FILE... [--sample ID] [--check] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--check` | bool | exit 1 if changed |
| `--out` | path | output file |

Output: JSON, schema `raw-cache/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `file index`, [`raw info`](#raw-info).

## `raw masscal`

Lock mass check: ion m/z error.

```
mzlab-cli raw masscal FILE [--set NAME=VALUE,...] [--sample ID] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--set` | set | NAME=VALUE |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--out` | path | output file |

Output: JSON, schema `massacc/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `qc.mass_accuracy`, [`raw info`](#raw-info), [`raw xic`](#raw-xic).

## `raw log`

One log series of a .raw.

```
mzlab-cli raw log FILE --series ID [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--series` | string | status:... or trailer:... |
| `--out` | path | output file |

Output: JSON, schema `raw-log/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `file method`, [`raw info`](#raw-info), `trace chrom`.

## `raw xic`

Peak or trace at a mass and time.

```
mzlab-cli raw xic FILE... --mz LIST --rt A,B [--da D] [--ms-level N] [--polarity +|-] [--mz-offset OFFSET] [--set NAME=VALUE,...] [--sample ID] [--limit N] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--mz` | list | m/z |
| `--rt` | string | min: A,B or A |
| `--da` | string | tolerance, Da |
| `--ms-level` | string | MS level, default 1 |
| `--polarity` | string | + or - |
| `--mz-offset` | string | Da, or auto:MZ[@RT] |
| `--set` | set | NAME=VALUE |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--limit` | string | max rows, default 50 |
| `--dry-run` | bool | check only |
| `--out` | path | output file |
| `--ions` | bool | also in ions |
| `--scan-type` | string | scan type |

Output: JSON, schema `raw-xic/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `quant targets`, `trace xic`, [`raw info`](#raw-info).

## `raw scan`

Window spectrum minus background.

```
mzlab-cli raw scan FILE... --rt A,B [--side MIN] [--gap MIN] [--bin nominal|0.1] [--mz-range LO,HI] [--top N] [--channel ID] [--ms-level N] [--polarity +|-] [--mz-offset OFFSET] [--set NAME=VALUE,...] [--sample ID] [--limit N] [--full DIR] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--rt` | string | min: A,B or A |
| `--side` | string | min side width, min |
| `--gap` | string | window-side gap, min |
| `--bin` | string | bins: nominal or 0.1 |
| `--mz-range` | string | m/z range LO,HI |
| `--top` | string | bins kept by net, 0 = all |
| `--channel` | string | channel id, e.g. ms:ms1 |
| `--ms-level` | string | MS level, default 1 |
| `--polarity` | string | + or - |
| `--mz-offset` | string | Da, or auto:MZ[@RT] |
| `--set` | set | NAME=VALUE |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--limit` | string | max rows, default 50 |
| `--full` | path | every part + SHA-256 |
| `--dry-run` | bool | check only |
| `--out` | path | output file |

Output: JSON, schema `raw-scan/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: [`raw xic`](#raw-xic), `spectrum get`, [`raw info`](#raw-info).

## `raw ms2`

MS2 by precursor.

```
mzlab-cli raw ms2 list|spectrum|xic|find|checks FILE [--precursor P] [--product LIST] [--loss LIST] [--formula LIST] [--rt A,B] [--tol DA] [--ppm P] [--ce E] [--top N] [--bin nominal|0.1] [--da D] [--set NAME=VALUE,...] [--polarity +|-] [--sample ID] [--limit N] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `list|spectrum|xic|find|checks` | value | yes |
| `FILE` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--precursor` | string | m/z |
| `--product` | list | product m/z list |
| `--loss` | list | Da or formula |
| `--formula` | list | start ion formula |
| `--rt` | string | min: A,B or A |
| `--tol` | string | 10ppm or 0.2da |
| `--ppm` | string | ppm |
| `--ce` | string | collision energy, eV |
| `--top` | string | bins kept by net, 0 = all |
| `--bin` | string | bins: nominal or 0.1 |
| `--da` | string | tolerance, Da |
| `--set` | set | NAME=VALUE |
| `--polarity` | string | + or - |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--limit` | string | max rows, default 50 |
| `--dry-run` | bool | check only |
| `--out` | path | output file |

Output: JSON, schema `raw-ms2/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `spectrum get`, [`raw xic`](#raw-xic), `spectrum compare`.

## `raw where`

Where is this m/z.

```
mzlab-cli raw where FILE... --mz X [--ppm N] [--tol DA] [--polarity +|-] [--sample ID] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--mz` | string | m/z |
| `--ppm` | string | ppm |
| `--tol` | string | 10ppm or 0.2da |
| `--polarity` | string | + or - |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--dry-run` | bool | check only |
| `--out` | path | output file |

Output: Text, schema `raw-where/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: [`raw xic`](#raw-xic), [`raw ms2`](#raw-ms2), `trace xic`.

## `raw mdf`

Mass-defect-filtered trace.

```
mzlab-cli raw mdf FILE... --md LO-HI [--mz LO,HI] [--ms-level N] [--polarity +|-] [--sample ID] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--md` | string | mass defect window LO-HI |
| `--mz` | string | m/z |
| `--ms-level` | string | MS level, default 1 |
| `--polarity` | string | + or - |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--dry-run` | bool | check only |
| `--out` | path | output file |

Output: Text, schema `raw-mdf/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: [`raw xic`](#raw-xic), [`raw where`](#raw-where), [`raw scan`](#raw-scan).

## `raw isotopes`

M+1, M+2 vs a formula.

```
mzlab-cli raw isotopes FILE... --mz M --rt A,B [--formula F [--adduct A]] [--set NAME=VALUE,...] [--figure PATH] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--mz` | string | m/z |
| `--rt` | string | min: A,B or A |
| `--formula` | string | start ion formula |
| `--adduct` | string | adduct, signed shift |
| `--set` | set | NAME=VALUE |
| `--figure` | path | SVG file |
| `--out` | path | output file |
| `--bin` | string | bins: nominal or 0.1 |
| `--ms-level` | string | MS level, default 1 |
| `--polarity` | string | + or - |
| `--mz-offset` | string | Da, or auto:MZ[@RT] |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--dry-run` | bool | check only |

Output: JSON, schema `raw-isotopes/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `ion pattern`, [`raw xic`](#raw-xic), [`raw scan`](#raw-scan).

## `raw companions`

Masses rising and falling with M.

```
mzlab-cli raw companions FILE... --mz M --rt A,B [--mz-range LO,HI] [--list PATH] [--set NAME=VALUE,...] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--mz` | string | m/z |
| `--rt` | string | min: A,B or A |
| `--mz-range` | string | m/z range LO,HI |
| `--list` | path | list names |
| `--set` | set | NAME=VALUE |
| `--out` | path | output file |
| `--ms-level` | string | MS level, default 1 |
| `--polarity` | string | + or - |
| `--mz-offset` | string | Da, or auto:MZ[@RT] |
| `--sample` | string | ids: 1,3,5 or 2-4 |
| `--limit` | string | max rows, default 50 |
| `--dry-run` | bool | check only |

Output: JSON, schema `raw-companions/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: `features.companions`, [`raw isotopes`](#raw-isotopes), [`raw scan`](#raw-scan).

## `raw profile`

Time course and shape per series.

```
mzlab-cli raw profile FILE... --mz M --rt A,B --samples PATH [--quantity area|height] [--set NAME=VALUE,...] [--figure PATH] [--dry-run] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--mz` | string | m/z |
| `--rt` | string | min: A,B or A |
| `--samples` | path | samples/1 file |
| `--quantity` | area\|height | area or height |
| `--set` | set | NAME=VALUE |
| `--figure` | path | SVG file |
| `--dry-run` | bool | check only |
| `--out` | path | output file |
| `--da` | string | tolerance, Da |
| `--ms-level` | string | MS level, default 1 |
| `--polarity` | string | + or - |
| `--mz-offset` | string | Da, or auto:MZ[@RT] |
| `--sample` | string | ids: 1,3,5 or 2-4 |

Output: JSON, schema `raw-profile/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable), 5 (selector not found), 6 (output write or external source failure).

See also: [`raw xic`](#raw-xic), `sample table`, `quant.kinetics`.
