use crate::extractor::ExtractOptions;
use crate::punch::punch_hole;
use crate::size::format_size;
use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;
use tar::Archive;
use xz2::read::XzDecoder;
use zstd::stream::read::Decoder as ZstdDecoder;

struct PunchReader {
    file: File,
    punch_file: File,
    bytes_read: u64,
    last_punched: u64,
    chunk_size: u64,
    total_punched: u64,
    enabled: bool,
    verbose: bool,
    quiet: bool,
}

impl PunchReader {
    fn new(file: File, chunk_size: u64, enabled: bool, verbose: bool, quiet: bool) -> Result<Self> {
        let punch_file = file.try_clone()?;
        Ok(Self {
            file,
            punch_file,
            bytes_read: 0,
            last_punched: 0,
            chunk_size,
            total_punched: 0,
            enabled,
            verbose,
            quiet,
        })
    }
}

impl Read for PunchReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.file.read(buf)?;
        if n > 0 {
            self.bytes_read += n as u64;
            if self.enabled && self.bytes_read - self.last_punched >= self.chunk_size {
                let len = self.bytes_read - self.last_punched;
                match punch_hole(&self.punch_file, self.last_punched, len) {
                    Ok(punched) => {
                        self.total_punched += punched;
                        self.last_punched += punched;
                        if self.verbose && !self.quiet {
                            println!(
                                "  -> Ate {} from archive (total freed: {})",
                                format_size(punched),
                                format_size(self.total_punched)
                            );
                        }
                    }
                    Err(e) => {
                        if !self.quiet {
                            eprintln!("Warning: hole punch failed ({e}); continuing without punch");
                        }
                        self.enabled = false;
                    }
                }
            }
        }
        Ok(n)
    }
}

pub fn extract_tar(archive_path: &Path, opts: &ExtractOptions) -> Result<()> {
    let file = if opts.dry_run || opts.no_punch {
        File::open(archive_path)
    } else {
        OpenOptions::new().read(true).write(true).open(archive_path)
    }
    .with_context(|| format!("Failed to open '{}'", archive_path.display()))?;

    let archive_size = file.metadata()?.len();

    if !opts.dry_run {
        fs::create_dir_all(&opts.output)
            .with_context(|| format!("Failed to create output dir '{}'", opts.output.display()))?;
    }

    let punch_enabled = !opts.no_punch && !opts.dry_run;
    let reader = PunchReader::new(file, opts.chunk_size, punch_enabled, opts.verbose, opts.quiet)?;

    let name = archive_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    let decoder: Box<dyn Read> = if name.ends_with(".tar.xz") || name.ends_with(".txz") {
        Box::new(XzDecoder::new(reader))
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        Box::new(GzDecoder::new(reader))
    } else if name.ends_with(".tar.zst") || name.ends_with(".tzst") {
        Box::new(ZstdDecoder::new(reader)?)
    } else {
        Box::new(reader)
    };

    let mut archive = Archive::new(decoder);
    archive.set_overwrite(opts.overwrite);

    if opts.dry_run {
        let mut total_size: u64 = 0;
        for entry in archive.entries()? {
            let entry = entry?;
            total_size = total_size.saturating_add(entry.size());
        }
        if !opts.quiet {
            println!(
                "Would extract {} from {}",
                format_size(total_size),
                format_size(archive_size)
            );
        }
        return Ok(());
    }

    archive
        .unpack(&opts.output)
        .with_context(|| format!("Failed to unpack '{}'", archive_path.display()))?;

    drop(archive);

    if !opts.no_punch && !opts.keep_empty {
        fs::remove_file(archive_path)
            .with_context(|| format!("Failed to remove '{}'", archive_path.display()))?;
    }

    if !opts.quiet {
        println!(
            "Extracted '{}' (freed {} archive)",
            archive_path.display(),
            format_size(archive_size)
        );
    }

    Ok(())
}
