use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "zipeater",
    version,
    args_conflicts_with_subcommands = true,
    about = "Extract compressed archives while eating (deleting) processed chunks on-the-fly to save disk space"
)]
pub struct Cli {
    #[arg(long, help = "Check GitHub for updates and upgrade zipeater")]
    pub upgrade: bool,

    #[command(flatten)]
    pub extract_args: ExtractArgs,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Args, Debug)]
pub struct ExtractArgs {
    #[arg(help = "Path to the archive file (.zip, .tar.xz, .tar.gz, .tar.zst, .tar)")]
    pub archive: Option<PathBuf>,

    #[arg(short, long, help = "Target output directory (defaults to the archive's directory)")]
    pub output: Option<PathBuf>,

    #[arg(short, long, default_value = "64M", help = "Chunk threshold before punching holes (e.g. 16M, 64M, 256M)")]
    pub chunk_size: String,

    #[arg(long, default_value = "8M", help = "Maximum I/O copy buffer size in RAM (e.g. 4M, 8M, 64M)")]
    pub max_ram: String,

    #[arg(short, long, help = "Password for encrypted archives")]
    pub password: Option<String>,

    #[arg(long, help = "Overwrite existing files in the output directory")]
    pub overwrite: bool,

    #[arg(long, help = "Simulate extraction and report space savings without modifying files")]
    pub dry_run: bool,

    #[arg(long, help = "Keep the empty (hole-punched) archive file instead of deleting it at the end")]
    pub keep_empty: bool,

    #[arg(long, help = "Disable fallocate hole punching (normal extraction)")]
    pub no_punch: bool,

    #[arg(short, long, help = "Print detailed progress")]
    pub verbose: bool,

    #[arg(short, long, help = "Suppress non-error output")]
    pub quiet: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(alias = "x", about = "Extract an archive while freeing disk space as chunks are processed")]
    Extract(ExtractArgs),

    #[command(alias = "i", about = "Inspect an archive without extracting or modifying it")]
    Info {
        #[arg(help = "Path to the archive file")]
        archive: PathBuf,

        #[arg(short, long, help = "Password for encrypted archives")]
        password: Option<String>,
    },
}
