# Markdown memory curator

Review repeated notes and changelog entries in a local Markdown vault.
The executable uses only the Rust standard library. It runs on Unix with
Rust 1.89 or later and requires no model, network service or scripting runtime.

## A nightly review

Build with `cargo build --locked --offline`. Run the first command from a
scheduler of your choice. Keep approval interactive.

```sh
tool=target/debug/markdown-memory-curator-rs
"$tool" --vault ./notes nightly
"$tool" --vault ./notes status
"$tool" --vault ./notes approve ID1 ID2
```

Replace the IDs with values from the first column of the review list.
Inspect the displayed path and original line numbers before approving.
The vault defaults to the current directory. `propose` and `nightly` both
refresh the queue. Neither rewrites notes. Each ID covers one file.
`status` reads the saved list. `approve` checks the complete selection against
a fresh scan and rejects unknown or stale entries.

The scan visits visible UTF-8 Markdown files recursively and skips symlinks.
Within a section, the first matching top-level bullet or isolated single-line
note wins. Trailing whitespace is ignored for comparison. Headings reset
the comparison. Fenced code, initial front matter and indented text are
preserved. This is a line-based review aid. Read proposed changes carefully
for complex lists and intentional repetition.

## Storage and recovery

The tool locks the state directory while running. The review list lives in
`.curator/pending.tsv`. Each approved file gets an exact backup in
`.curator/backups/ID.md` before replacement. A conflicting backup stops the
rewrite. Files are staged, synced and renamed within the destination directory.
Approval is atomic per file. A later error can leave earlier approvals applied.
Keep other editors idle while approving. To undo an approval, compare the
backup with the current file, restore its contents and run `propose` again.
Keep the vault and its backups private.

## Check

Run `cargo test --locked --offline` and
`cargo clippy --locked --offline --all-targets -- -D warnings`.
Tests use temporary vaults and cover repeat scans, selective approvals, stale
proposals, conflicts and exact backup bytes.

MIT licensed. See [LICENSE](LICENSE).
