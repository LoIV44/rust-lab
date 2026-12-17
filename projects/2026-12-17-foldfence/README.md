# FoldFence

Two scripts export train/validation splits. Are they describing the same rows, groups and folds? FoldFence checks that contract locally, even if the rows arrive in a different order.

```sh
cargo run --locked --offline -- examples/reference.tsv examples/reordered.tsv
```

```text
match left_rows=5 right_rows=5 left_only=0 right_only=0 assignment_changes=0 left_split_groups=0 right_split_groups=0 labels=not_checked
```

Each manifest is a **headerless** UTF-8 TSV: one `id<TAB>group<TAB>fold` record per line. IDs must be unique, and all rows in a group must belong to the same held-out fold within each file. Fold names are opaque strings: `1` and `01` differ. Valid identifiers are compared as written, including case and leading or trailing spaces. Empty or whitespace-only fields and control characters are rejected. LF and CRLF are supported, including a final line without a newline. Limits: 8 MiB per file and 4,096 bytes per line, including the line ending.

If the exports also describe probability columns, pass two ordered label files:

```sh
cargo run --locked --offline -- examples/reference.tsv examples/reordered.tsv \
  examples/reference.labels examples/swapped.labels
```

This deliberately returns a violation: `fern` and `moth` were swapped. Labels are one per line, unique and matched in order.

| Exit | Meaning |
| --- | --- |
| 0 | The contract matches. |
| 1 | One or more rows, assignments, group constraints or label columns don't match. |
| 2 | Invalid arguments, malformed input or an I/O problem. |

## A matching manifest doesn't certify prediction order

The five fictional rows in the example have the same membership even though two pairs are reversed. Give the reference order the correct labels `fern, moth, fern, moth, reed`. Perfect predictions exported in the other order read `moth, fern, moth, fern, reed`. Position-based scoring makes all four swapped rows wrong, even though FoldFence correctly reports a split match. On those four rows alone, accuracy goes from 100% to 0%.

Export in a shared order or perform a one-to-one ID join that reorders predictions and IDs together before scoring. FoldFence does not open prediction files, prove the absence of content leakage, or validate preprocessing, metrics or statistical conclusions.

No dependencies, network access or input mutation.

```sh
cargo test --locked --offline
```
