use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "zipeater",
    version,
    about = "Extract compressed archives while eating (deleting) processed chunks on-the-fly to save disk space"
)]
pub struct Cli {
    /// Check GitHub for updates and upgrade zipeater
    #[arg(long)]
    pub upgrade: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Extract an archive while freeing disk space as chunks are processed
    #[command(alias = "x")]
    Extract {
        /// Path to the archive file (.zip)
        archive: PathBuf,

        /// Target output directory (defaults to the archive's directory)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Chunk threshold before punching holes in the archive (e.g. 16M, 64M, 256M)
        #[arg(short, long, default_value = "64M")]
        chunk_size: String,

        /// Maximum I/O copy buffer size in RAM (e.g. 4M, 8M, 64M)
        #[arg(long, default_value = "8M")]
        max_ram: String,

        /// Password for encrypted archives
        #[arg(short, long)]
        password: Option<String>,

        /// Overwrite existing files in the output directory
        #[arg(long)]
        overwrite: bool,

        /// Simulate extraction and report space savings without modifying files
        #[arg(long)]
        dry_run: bool,

        /// Keep the empty (hole-punched) archive file instead of deleting it at the end
        #[arg(long)]
        keep_empty: bool,

        /// Disable fallocate hole punching (normal extraction)
        #[arg(long)]
        no_punch: bool,

        /// Print detailed progress for each file
        #[arg(short, long)]
        verbose: bool,

        /// Suppress non-error output
        #[arg(short, long)]
        quiet: bool,
    },

    /// Inspect an archive without extracting or modifying it
    #[command(alias = "i")]
    Info {
        /// Path to the archive file (.zip)
        archive: PathBuf,

        /// Password for encrypted archives
        #[arg(short, long)]
        password: Option<String>,
    },
}
