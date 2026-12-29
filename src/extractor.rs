use crate::punch::punch_hole;
use crate::size::format_size;
use anyhow::{bail, Context, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use zip::ZipArchive;

pub struct ExtractOptions {
    pub output: std::path::PathBuf,
    pub chunk_size: u64,
    pub max_ram: usize,
    pub password: Option<String>,
    pub overwrite: bool,
    pub dry_run: bool,
    pub keep_empty: bool,
    pub no_punch: bool,
    pub verbose: bool,
    pub quiet: bool,
}

pub fn print_info(archive_path: &Path, password: Option<&str>) -> Result<()> {
    let file = File::open(archive_path)
        .with_context(|| format!("Failed to open '{}'", archive_path.display()))?;
    let archive_size = file.metadata()?.len();
    let mut archive = ZipArchive::new(file).context("Failed to read ZIP archive")?;

    let mut total_uncompressed: u64 = 0;
    let mut file_count: usize = 0;
    let mut dir_count: usize = 0;
    let mut encrypted_count: usize = 0;

    for i in 0..archive.len() {
        let entry = match password {
            Some(pw) => archive.by_index_decrypt(i, pw.as_bytes())?,
            None => archive.by_index(i)?,
        };
        if entry.is_dir() {
            dir_count += 1;
        } else {
            file_count += 1;
            total_uncompressed = total_uncompressed.saturating_add(entry.size());
        }
        if entry.encrypted() {
            encrypted_count += 1;
        }
    }

    println!("Archive:      {}", archive_path.display());
    println!("Archive size: {}", format_size(archive_size));
    println!("Extracted:    {}", format_size(total_uncompressed));
    println!("Files:        {file_count} ({dir_count} dirs)");
    if encrypted_count > 0 {
        println!("Encrypted:    {encrypted_count} entries");
    }
    Ok(())
}

pub fn extract_zip(archive_path: &Path, opts: &ExtractOptions) -> Result<()> {
    let file = if opts.dry_run || opts.no_punch {
        File::open(archive_path)
    } else {
        OpenOptions::new().read(true).write(true).open(archive_path)
    }
    .with_context(|| format!("Failed to open '{}'", archive_path.display()))?;

    let punch_file = file.try_clone()?;
    let archive_size = file.metadata()?.len();
    let mut archive = ZipArchive::new(file).context("Failed to read ZIP archive")?;

    if !opts.dry_run {
        fs::create_dir_all(&opts.output)
            .with_context(|| format!("Failed to create output dir '{}'", opts.output.display()))?;
    }

    let buf_size = opts.max_ram.clamp(4096, 256 * 1024 * 1024);
    let mut buffer = vec![0u8; buf_size];

    let mut pending_start: Option<u64> = None;
    let mut pending_end: u64 = 0;
    let mut total_punched: u64 = 0;
    let mut total_extracted: u64 = 0;
    let total_entries = archive.len();

    let mut current_password = opts.password.clone();
    let archive_name = archive_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("archive.zip");

    for i in 0..total_entries {
        let mut entry = loop {
            let res = match current_password.as_deref() {
                Some(pw) => archive.by_index_decrypt(i, pw.as_bytes()),
                None => archive.by_index(i),
            };
            match res {
                Ok(e) => break e,
                Err(zip::result::ZipError::InvalidPassword) => {
                    if current_password.is_some() {
                        eprintln!("Wrong password.");
                    }
                    let pw = rpassword::prompt_password(format!("password for {archive_name}: "))
                        .context("Failed to read password")?;
                    current_password = Some(pw);
                }
                Err(zip::result::ZipError::UnsupportedArchive(msg))
                    if msg.contains("Password") || msg.contains("password") =>
                {
                    let pw = rpassword::prompt_password(format!("password for {archive_name}: "))
                        .context("Failed to read password")?;
                    current_password = Some(pw);
                }
                Err(e) => return Err(e).with_context(|| format!("Failed to read entry #{i}")),
            }
        };

        let Some(rel_path) = entry.enclosed_name() else {
            if !opts.quiet {
                eprintln!("Skipping unsafe path: {:?}", entry.name());
            }
            continue;
        };

        let out_path = opts.output.join(&rel_path);
        let data_start = entry.data_start();
        let compressed_size = entry.compressed_size();

        if entry.is_dir() {
            if !opts.dry_run {
                fs::create_dir_all(&out_path)?;
            }
            continue;
        }

        if out_path.exists() && !opts.overwrite && !opts.dry_run {
            bail!(
                "Output file already exists: '{}' (use --overwrite to replace)",
                out_path.display()
            );
        }

        if opts.verbose && !opts.quiet {
            println!(
                "[{}/{}] {} ({})",
                i + 1,
                total_entries,
                rel_path.display(),
                format_size(entry.size())
            );
        }

        if !opts.dry_run {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)
                .with_context(|| format!("Failed to create '{}'", out_path.display()))?;
            loop {
                let n = entry.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                out_file.write_all(&buffer[..n])?;
                total_extracted += n as u64;
            }
        } else {
            total_extracted += entry.size();
        }

        if let Some(data_start) = data_start {
            let entry_end = data_start.saturating_add(compressed_size);
            match pending_start {
                None => {
                    pending_start = Some(data_start);
                    pending_end = entry_end;
                }
                Some(start) => {
                    if data_start >= pending_end {
                        pending_end = entry_end;
                    } else {
                        pending_start = Some(start.min(data_start));
                        pending_end = pending_end.max(entry_end);
                    }
                }
            }
        }

        if let Some(start) = pending_start {
            let pending_len = pending_end.saturating_sub(start);
            if pending_len >= opts.chunk_size && !opts.no_punch && !opts.dry_run {
                match punch_hole(&punch_file, start, pending_len) {
                    Ok(punched) => {
                        total_punched += punched;
                        if opts.verbose && !opts.quiet {
                            println!(
                                "  -> Ate {} from archive (total freed: {})",
                                format_size(punched),
                                format_size(total_punched)
                            );
                        }
                    }
                    Err(e) => {
                        if !opts.quiet {
                            eprintln!("Warning: hole punch failed ({e}); continuing without punch");
                        }
                    }
                }
                pending_start = None;
                pending_end = 0;
            }
        }
    }

    if let Some(start) = pending_start {
        let pending_len = pending_end.saturating_sub(start);
        if pending_len > 0 && !opts.no_punch && !opts.dry_run {
            if let Ok(punched) = punch_hole(&punch_file, start, pending_len) {
                total_punched += punched;
            }
        }
    }

    drop(archive);
    drop(punch_file);

    if !opts.dry_run && !opts.no_punch && !opts.keep_empty {
        fs::remove_file(archive_path)
            .with_context(|| format!("Failed to remove '{}'", archive_path.display()))?;
    }

    if !opts.quiet {
        let action = if opts.dry_run { "Would extract" } else { "Extracted" };
        println!(
            "{action} {} from {} (freed {} on-the-fly)",
            format_size(total_extracted),
            format_size(archive_size),
            format_size(total_punched)
        );
    }

    Ok(())
}
