#!/usr/bin/env bash
set -euo pipefail

REPO_URL="https://github.com/0xSudoNotFound/zipeater"
INSTALL_DIR="/usr/local/bin"

echo "==> Installing zipeater..."

if ! command -v cargo >/dev/null 2>&1; then
    echo "==> Rust/Cargo not found. Installing via rustup..."
    if command -v curl >/dev/null 2>&1; then
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- https://sh.rustup.rs | sh -s -- -y
    else
        echo "Error: curl or wget is required to install Rust." >&2
        exit 1
    fi
    # shellcheck source=/dev/null
    source "$HOME/.cargo/env"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if [ -f "Cargo.toml" ] && grep -q 'name = "zipeater"' Cargo.toml; then
    BUILD_DIR="."
else
    echo "==> Cloning $REPO_URL..."
    git clone --depth 1 "$REPO_URL" "$TMP_DIR/zipeater"
    BUILD_DIR="$TMP_DIR/zipeater"
fi

echo "==> Building release binary..."
(cd "$BUILD_DIR" && cargo build --release)

BIN_PATH="$BUILD_DIR/target/release/zipeater"

if [ -w "$INSTALL_DIR" ]; then
    cp "$BIN_PATH" "$INSTALL_DIR/zipeater"
    chmod +x "$INSTALL_DIR/zipeater"
elif command -v sudo >/dev/null 2>&1; then
    sudo cp "$BIN_PATH" "$INSTALL_DIR/zipeater"
    sudo chmod +x "$INSTALL_DIR/zipeater"
else
    INSTALL_DIR="$HOME/.local/bin"
    mkdir -p "$INSTALL_DIR"
    cp "$BIN_PATH" "$INSTALL_DIR/zipeater"
    chmod +x "$INSTALL_DIR/zipeater"
    echo "==> Installed to $INSTALL_DIR/zipeater (make sure $INSTALL_DIR is in your PATH)"
fi

echo "==> Done! Run 'zipeater --help' to get started."
