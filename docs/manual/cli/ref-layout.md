# `layout`: command reference

A saved arrangement of the Data panels.

Generated from `mzlab-cli commands --json layout`. Every command also has `--json` and `--help`; the [overview](reference.md) lists the families.

## `layout check`

Check a panel layout.

```
mzlab-cli layout check FILE [--out PATH]
```

| Argument | Kind | Required |
|---|---|---|
| `FILE` | path | yes |

| Flag | Type | Meaning |
|---|---|---|
| `--out` | path | output file |

Output: JSON, schema `layout_check/1`.

Exit codes: 0 (ok), 1 (data error; partial output), 3 (plan, schema or integrity), 4 (input missing or unreadable).
