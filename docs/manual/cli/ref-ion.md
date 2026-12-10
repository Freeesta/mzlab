# `ion`: command reference

Masses, isotope patterns and formulas.

Generated from `mzlab-cli commands --json ion`. Every command also has `--json` and `--help`; the [overview](reference.md) lists the families.

## `ion mz`

M/z of an ion with a signed shift.

```
mzlab-cli ion mz TEXT [--adduct A]
```

| Argument | Kind | Required |
|---|---|---|
| `TEXT` | value | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--adduct` | string | adduct, signed shift |
| `--out` | path | output file |

Output: JSON, schema `ion_mz/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 6 (output write or external source failure).

## `ion pattern`

Isotope pattern.

```
mzlab-cli ion pattern FORMULA ADDUCT [--mass MZ] [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FORMULA` | value | yes |
| `ADDUCT` | value | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--mass` | string | whole-ion m/z |
| `--out` | path | output file |

Output: JSON, schema `ion_pattern/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 6 (output write or external source failure).

See also: `features.group`, [`ion mz`](#ion-mz).

## `ion fit`

Pattern vs spectrum.

```
mzlab-cli ion fit SPEC.json|- [--set NAME=VALUE,...]
```

| Argument | Kind | Required |
|---|---|---|
| `SPEC.json` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--set` | set | NAME=VALUE |

Output: JSON, schema `iso-fit/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable).

See also: [`ion pattern`](#ion-pattern), `spectrum get`, `raw isotopes`.

## `ion formula`

Formulas of an m/z.

```
mzlab-cli ion formula MZ [--json]
```

| Argument | Kind | Required |
|---|---|---|
| `MZ` | value | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--spectrum` | path | the RAW spectrum around the ion, one `mz intensity` pair per line (- = standard input); the engine centroids and cuts it, reads the isotope peaks (-0.5 to +6.5 m/z) for the isotope score and measures M+1/M and M+2/M |
| `--ms2` | path | mzML with MS2 scans |
| `--set` | set | NAME=VALUE |
| `--out` | path | output file |

Output: JSON.

Exit codes: 0 (ok), 2 (usage), 4 (input missing or unreadable), 6 (output write or external source failure).

See also: [`ion pattern`](#ion-pattern), `raw isotopes`.

## `ion match`

What a number may be: losses, adducts.

```
mzlab-cli ion match X --tables FILE.json [--set hr=1 ppm=N]
```

| Argument | Kind | Required |
|---|---|---|
| `X` | value | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--tables` | path | JSON tables |
| `--set` | set | NAME=VALUE |
| `--out` | path | output file |

Output: JSON, schema `mz-match/1`.

Exit codes: 0 (ok), 2 (usage), 4 (input missing or unreadable), 6 (output write or external source failure).

See also: `features.group`, `features.companions`, [`ion mz`](#ion-mz).

## `ion elements`

Periodic table.

```
mzlab-cli ion elements [--json]
```

| Flag | Type | Meaning |
|---|---|---|
| `--out` | path | output file |

Output: Text, schema `elements/1`.

Exit codes: 0 (ok), 2 (usage), 6 (output write or external source failure).
