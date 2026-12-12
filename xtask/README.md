# xtask

`xtask` is the repository's internal maintenance CLI for synchronizing validator
messages and generating the public documentation and site.

Requires Rust 1.100 or newer.

## Commands

Run these commands from the workspace root. The synchronization command reads
English templates under `crates/koruma-collection/i18n/`; the documentation
generators read `book/src`, and the site build reads `web`. Use
`cargo xtask --help` for the complete argument reference.

| Command | Purpose |
| --- | --- |
| `cargo xtask sync-display-ftl` | Update validator `Display` implementations from English Fluent templates |
| `cargo xtask sync-display-ftl --check` | Check message synchronization without writing files |
| `cargo xtask build book` | Build the mdBook into `web/public/book` |
| `cargo xtask build llms-txt` | Generate the public LLM documentation files from the book |
| `cargo xtask build web` | Build the release site into `web/dist` |

## Synchronizing validator messages

Run `cargo xtask sync-display-ftl --check --verbose` to preview pending changes.
Each English message ID must be unique within its file. For `ip_validation`,
the command also checks each English selector label against `IpKind`'s
`Display` output. If a label changes, update `IpKind` in `format/ip.rs` to
match the English template before rerunning the command.

In update mode, the command stages replacements beside their destinations before changing any
source files. If staging fails, fix the reported error and rerun the command.
Each replacement is atomic individually. If a final rename fails, earlier
replacements may already have succeeded.
