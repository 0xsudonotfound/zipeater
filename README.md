<p align="center">
  <img src="assets/zipeater.jpeg" alt="zipeater" width="600" />
</p>

# zipeater

Extract compressed archives on Linux while **eating (deleting) processed chunks on-the-fly** using `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)`, so you never need free disk space for both the archive and the extracted files at the same time.

## Quick Install (All Linux Distros)

```bash
curl -sSf https://raw.githubusercontent.com/0xSudoNotFound/zipeater/main/install.sh | bash
```

Or with Cargo:

```bash
cargo install --git https://github.com/0xSudoNotFound/zipeater
```

## Usage

```bash
# Extract to the archive's directory (eats 64MB chunks on-the-fly, deletes archive when done)
zipeater x archive.zip

# Extract to a specific directory with custom chunk & RAM limits
zipeater extract archive.zip -o /path/to/out --chunk-size 128M --max-ram 16M

# Inspect archive without modifying it
zipeater info archive.zip

# Dry-run simulation
zipeater x archive.zip --dry-run

# Self-upgrade from GitHub
zipeater --upgrade
```

## Features

- **Zero double-storage:** Frees disk blocks as chunks are extracted (`ext4`, `xfs`, `btrfs`, `f2fs`).
- **Encrypted archives:** Supports `--password` or interactive hidden prompt (`password for xxx.zip:`).
- **RAM cap:** Control copy buffer memory with `--max-ram` (default `8M`).
- **Safe fallback:** Automatically continues if the filesystem does not support `fallocate` hole punching (or use `--no-punch`).

## License

MIT — [Atakan Karakuş (0xSudoNotFound)](https://github.com/0xSudoNotFound)
