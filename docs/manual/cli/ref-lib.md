# `lib`: command reference

Spectral libraries: which packages to download for your files, and a lookup across installed libraries.

Generated from `mzlab-cli commands --json lib`. Every command also has `--json` and `--help`; the [overview](reference.md) lists the families.

## `lib default`

Default packages.

```
mzlab-cli lib default [FILE...] --catalog PATH|URL
```

| Argument | Kind | Required |
|---|---|---|
| `FILE...` | path | no |

| Flag | Type | Meaning |
|---|---|---|
| `--catalog` | path | file or https |
| `--out` | path | output file |

Output: JSON, schema `lib-default/1`.

Exit codes: 0 (ok), 2 (usage), 3 (plan, schema or integrity), 4 (input missing or unreadable), 6 (output write or external source failure).

Exit 3 also means a file was read only in part: the answer is still whole (on stdout, or in the file given to `--out`, with the warning on stderr).

## `lib find`

Library lookup.

```
mzlab-cli lib find ...
```

| Argument | Kind | Required |
|---|---|---|
| `......` | rest | no |

| Flag | Type | Meaning |
|---|---|---|
| `--by` | auto\|name\|formula\|inchikey\|mz |  |
| `--exact` | bool | a name must be the whole name (otherwise it only has to contain the text, ignoring case) |
| `--ppm` | string | ppm |
| `--limit` | string | max rows, default 50 |
| `--out` | path | output file |

Output: JSON, schema `lib-find/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 2 (usage), 4 (input missing or unreadable).
