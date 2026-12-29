<div align="center">

<img src="assets/zipeater.jpeg" alt="zipeater" width="620" />

# zipeater

**Extract compressed archives on Linux while eating processed chunks on-the-fly.**

[![Platform](https://img.shields.io/badge/platform-Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/0xSudoNotFound/zipeater)
[![Rust](https://img.shields.io/badge/built%20with-Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=for-the-badge)](LICENSE)
[![Version](https://img.shields.io/badge/version-v0.1.0-brightgreen?style=for-the-badge)](https://github.com/0xSudoNotFound/zipeater/releases)

</div>

---

## Why zipeater?

Normally, extracting a `30 GB` archive that unpacks to `60 GB` requires `90 GB` of total space.  
`zipeater` uses Linux's `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)` syscall to **free disk blocks from the archive as it extracts**, then deletes the empty archive when finished.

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
# Extract to the archive's directory (eats 64MB chunks on-the-fly)
zipeater x archive.zip

# Custom output directory, chunk size, and RAM buffer limit
zipeater extract archive.zip -o /path/to/out --chunk-size 128M --max-ram 16M

# Inspect archive without modifying it
zipeater info archive.zip

# Simulate extraction without touching disk
zipeater x archive.zip --dry-run

# Self-upgrade from GitHub
zipeater --upgrade
```

## Options

| Flag | Default | Description |
| :--- | :--- | :--- |
| `-o, --output <DIR>` | Archive's dir | Target extraction directory |
| `-c, --chunk-size <SIZE>` | `64M` | Freed chunk threshold before punching holes |
| `--max-ram <SIZE>` | `8M` | Maximum I/O copy buffer size in RAM |
| `-p, --password <PASS>` | Interactive | Password for encrypted archives (prompts if omitted) |
| `--overwrite` | `false` | Overwrite existing files |
| `--dry-run` | `false` | Simulate extraction and report space savings |
| `--keep-empty` | `false` | Keep the hole-punched archive instead of deleting it |
| `--no-punch` | `false` | Disable `fallocate` hole punching |
| `--upgrade` | `false` | Upgrade `zipeater` from GitHub |

## License

MIT — [Atakan Karakuş (0xSudoNotFound)](https://github.com/0xSudoNotFound)
