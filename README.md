# Byte Label

A tiny offline Rust CLI that checks exact file sizes against an upload limit.
No guesses, rounding, dependencies, or file contents read. It distinguishes
decimal KB (1,000 bytes) from binary KiB (1,024 bytes).

## Quick start

Requires Rust 1.70+ and Cargo. From this folder, run:

```sh
cargo run --locked --offline -- --demo
```

The demo shows why the same file can be over 200 KB and still fit within 200 KiB.
All sizes in the demo are illustrative. To check real files, use:

```sh
cargo run --locked --offline -- "200 KB" README.md
```

Pass multiple paths to check several files independently, or choose a limit such
as `"2.5 MiB"`. Quote limits with spaces. Units are case-sensitive and must
be explicit. Fractions must resolve to a whole number of bytes. Files exactly
at the limit fit. The tool reports logical file length, not allocated disk size,
HTTP request size, or decoded image size. It follows symlinks and rejects
directories and other non-regular files.

| Exit code | Meaning |
| --- | --- |
| 0 | All files fit |
| 1 | At least one file is over the limit |
| 2 | Invalid input or a file cannot be measured |

Demo and help return 0. No files are modified.

## Tests

```sh
cargo test --locked --offline
```
