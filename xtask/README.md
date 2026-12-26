# xtask

`xtask` is the repository's internal maintenance CLI for synchronizing validator
messages and generating the public documentation and site.

Requires Rust 1.101 or newer.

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
| `cargo xtask preview web` | Serve the generated site locally under its GitHub Pages base path |

The default build can run sync and show help without compiling the validator
crate or site. The book, LLM documentation, and preview commands automatically
rerun Cargo with `--locked --features docs`. Building the site uses
`--locked --features web` to include its route manifest. These commands use the
current Cargo workspace, including when invoked from a member directory.

## Synchronizing validator messages

Run `cargo xtask sync-display-ftl --check --verbose` to preview pending changes.
Sync can repair a stale field reference in a `write!` call as long as the Rust
source and format string still parse and the template placeholders resolve.

Each English message ID must be unique within its file. Use plain variables
for placeholders. Sync rejects Fluent selectors except for `$kind` in
`format.ftl`'s `ip_validation` message, where `IpKind`'s `Display` implementation
supplies the labels. Sync checks every occurrence against that implementation.
If a label changes, update `format/ip_kind.rs` to match the English template
before rerunning the command. The all-features tests check that the selector
keys match the Fluent derive.

In update mode, the command stages replacements beside their destinations before changing any
source files. If staging fails, fix the reported error and rerun the command.
Each replacement is atomic individually. If a final rename fails, earlier
replacements may already have succeeded.
