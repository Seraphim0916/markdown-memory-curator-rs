<div align="center">

# markdown-memory-curator-rs

<img src="docs/hero.png" alt="markdown-memory-curator scans a Markdown vault, proposes duplicate lines to remove, and rewrites a file only after you approve its ID" width="820"/>

[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![rust](https://img.shields.io/badge/rust-1.89%2B-orange)
![dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![platform](https://img.shields.io/badge/platform-unix-lightgrey)

**English** · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

</div>

## What is markdown-memory-curator-rs?

markdown-memory-curator-rs reviews repeated notes and changelog entries in a local Markdown vault. It lists what it would remove, waits, and rewrites a file only when you approve that file's ID. The executable uses only the Rust standard library. It runs on Unix with Rust 1.89 or later and needs no model, network service or scripting runtime.

## Quick start

```sh
# 1. Build (no crates to download)
cargo build --locked --offline
tool=target/debug/markdown-memory-curator-rs

# 2. Scan the vault and refresh the review list. Nothing is rewritten
"$tool" --vault ./notes nightly

# 3. Read the saved list again whenever you like
"$tool" --vault ./notes status

# 4. Approve the entries you agree with
"$tool" --vault ./notes approve ID1 ID2
```

Replace `ID1 ID2` with values from the first column of the review list. Each line of the list has an ID, a path and the original line numbers, and the list ends with a count:

```text
3f9c1a7b2d4e5f60	notes/a.md	remove lines [3]
pending=1
```

Inspect the path and the line numbers before you approve. Run step 2 from a scheduler of your choice, and keep step 4 interactive.

## Commands

```text
markdown-memory-curator-rs [--vault DIR] propose|nightly|status|approve ID...
```

| Command | What it does |
|---|---|
| `propose` | Scans the vault and replaces the review list. Rewrites no notes. |
| `nightly` | The same scan as `propose`, named for scheduled runs. |
| `status` | Prints the saved review list without scanning. |
| `approve ID...` | Checks the whole selection against a fresh scan, then backs up and rewrites each file. |

| Option | Default | Meaning |
|---|---|---|
| `--vault DIR` | current directory | The vault to work on. Put it before the command. |
| `--help`, `-h` | — | Print the usage line. |

Each ID covers one file, and it changes when the file's path or content changes. `approve` rejects unknown IDs, IDs that are not in the saved list, and entries whose file has changed since the list was made. If any ID in the selection fails that check, nothing is written.

## What counts as a duplicate

The scan visits visible Markdown files (`.md`) recursively. It skips symlinks and anything whose name starts with a dot. Files must be valid UTF-8.

- Within a section, the first matching top-level bullet (`- `, `* ` or `+ `) or isolated single-line note wins; later copies are proposed for removal.
- Trailing whitespace is ignored for the comparison.
- A heading, or a `---` or `===` line, starts a new section and resets the comparison.
- Fenced code, initial front matter and indented text are never touched. A bullet followed by an indented continuation is left alone.
- Lines that stay are kept byte for byte, including their line endings.

This is a line-based review aid. Read the proposed changes carefully for complex lists and intentional repetition.

## Storage and recovery

| Path in the vault | Contents |
|---|---|
| `.curator/` | State directory. It is locked while the tool runs; a second run reports `vault is busy`. |
| `.curator/pending.tsv` | The review list: ID, path, lines to remove. |
| `.curator/backups/ID.md` | An exact copy of each approved file, written before the replacement. |

- A backup that already exists with different content stops the rewrite.
- Files are staged, synced and renamed inside the destination directory, and the note keeps its permissions.
- Approval is atomic per file. A later error can leave earlier approvals applied.
- Keep other editors idle while approving.
- To undo an approval, compare the backup with the current file, restore its contents and run `propose` again.

Keep the vault and its backups private.

## Development

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
```

Tests use temporary vaults and cover repeat scans, selective approvals, stale proposals, conflicts and exact backup bytes. The crate forbids `unsafe` code.

## License

MIT. See [LICENSE](LICENSE).
