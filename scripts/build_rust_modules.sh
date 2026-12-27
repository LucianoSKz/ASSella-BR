#!/usr/bin/env bash
# Builds every rust/<crate>-rs PyO3 module and drops it into its Python package
# (rust/<crate>-rs/python/<pkg>/_native.abi3.so), where the enable blocks load it.
# Usage: scripts/build_rust_modules.sh
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_DIR/rust-target}"
export CARGO_TARGET_DIR="$TARGET_DIR"
export CARGO_PROFILE_RELEASE_STRIP="${CARGO_PROFILE_RELEASE_STRIP:-symbols}"

built=0
for manifest in "$REPO_DIR"/rust/*-rs/Cargo.toml; do
  crate_dir="$(dirname "$manifest")"
  crate="$(basename "$crate_dir")"
  pkg="${crate//-/_}"
  cargo build --release --locked --manifest-path "$manifest" --features python-module
  mkdir -p "$crate_dir/python/$pkg"
  cp "$TARGET_DIR/release/lib$pkg.so" "$crate_dir/python/$pkg/_native.abi3.so"
  built=$((built + 1))
done
echo "Built $built Rust Python modules in $TARGET_DIR"
