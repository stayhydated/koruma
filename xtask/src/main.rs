mod cli;
mod commands;

// Share the real Display implementation without compiling the validators being repaired.
#[path = "../../crates/koruma-collection/src/validators/format/ip_kind.rs"]
mod ip_kind;

use clap::Parser as _;

#[cfg(feature = "docs")]
use cli::PreviewCommand;
use cli::{BuildCommand, Cli, Command};

#[cfg(not(feature = "web"))]
fn run_with_feature(feature: &str) -> anyhow::Result<()> {
    use anyhow::Context as _;

    // Prefer the invoking Cargo's manifest when checkouts share a target directory.
    // Preserve the caller's cwd so the command still operates on their workspace.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let manifest = std::env::var_os("CARGO_MANIFEST_PATH")
        .unwrap_or_else(|| env!("CARGO_MANIFEST_PATH").into());
    let status = std::process::Command::new(cargo)
        .args(["run", "--locked", "-p", "xtask", "--manifest-path"])
        .arg(manifest)
        .args(["--features", feature, "--"])
        .args(std::env::args_os().skip(1))
        .status()
        .context("failed to launch Cargo for the requested xtask command")?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::SyncDisplayFtl(sync) => commands::sync_display_ftl::run(sync),
        #[cfg(feature = "web")]
        Command::Build {
            target: BuildCommand::Web,
        } => commands::build_web::run(),
        #[cfg(not(feature = "web"))]
        Command::Build {
            target: BuildCommand::Web,
        } => run_with_feature("web"),
        #[cfg(feature = "docs")]
        Command::Build {
            target: BuildCommand::Book,
        } => commands::build_book::run(),
        #[cfg(feature = "docs")]
        Command::Build {
            target: BuildCommand::LlmsTxt,
        } => commands::build_llms_txt::run(),
        #[cfg(feature = "docs")]
        Command::Preview {
            target: PreviewCommand::Web,
        } => commands::preview_web::run(),
        #[cfg(not(feature = "docs"))]
        Command::Build { .. } | Command::Preview { .. } => run_with_feature("docs"),
    }
}
