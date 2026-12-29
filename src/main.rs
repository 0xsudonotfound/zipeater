mod cli;
mod extractor;
mod punch;
mod size;
mod tar_extractor;

use anyhow::{bail, Context, Result};
use clap::{CommandFactory, Parser};
use cli::{Cli, Commands, ExtractArgs};
use extractor::{extract_zip, print_info, ExtractOptions};
use size::parse_size;
use std::path::Path;
use std::process::Command;
use tar_extractor::extract_tar;

fn run_upgrade() -> Result<()> {
    let current = env!("CARGO_PKG_VERSION");
    println!("Current version: v{current}");
    println!("Upgrading from https://github.com/0xSudoNotFound/zipeater ...");

    let status = Command::new("cargo")
        .args([
            "install",
            "--git",
            "https://github.com/0xSudoNotFound/zipeater",
            "--force",
        ])
        .status()
        .context("Failed to run `cargo install` for upgrade")?;

    if !status.success() {
        bail!("Upgrade failed (exit code: {:?})", status.code());
    }
    println!("zipeater upgraded successfully.");
    Ok(())
}

fn is_tar_archive(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    name.ends_with(".tar")
        || name.ends_with(".tar.xz")
        || name.ends_with(".txz")
        || name.ends_with(".tar.gz")
        || name.ends_with(".tgz")
        || name.ends_with(".tar.zst")
        || name.ends_with(".tzst")
}

fn run_extract(args: ExtractArgs) -> Result<()> {
    let Some(archive) = args.archive else {
        Cli::command().print_help()?;
        println!();
        return Ok(());
    };

    let resolved_output = args.output.unwrap_or_else(|| {
        archive
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf()
    });

    let opts = ExtractOptions {
        output: resolved_output,
        chunk_size: parse_size(&args.chunk_size)?,
        max_ram: parse_size(&args.max_ram)? as usize,
        password: args.password,
        overwrite: args.overwrite,
        dry_run: args.dry_run,
        keep_empty: args.keep_empty,
        no_punch: args.no_punch,
        verbose: args.verbose,
        quiet: args.quiet,
    };

    if is_tar_archive(&archive) {
        extract_tar(&archive, &opts)
    } else {
        extract_zip(&archive, &opts)
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.upgrade {
        return run_upgrade();
    }

    match cli.command {
        Some(Commands::Info { archive, password }) => print_info(&archive, password.as_deref()),
        Some(Commands::Extract(args)) => run_extract(args),
        None => run_extract(cli.extract_args),
    }
}
