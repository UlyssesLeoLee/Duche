#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
case "$target_dir" in /*) ;; *) target_dir="$root/$target_dir";; esac
cargo build --target-dir "$target_dir" -p nemesis-server --bin ice-server
exe="$target_dir/debug/ice-server"
if [[ -f "$exe.exe" ]]; then exe="$exe.exe"; fi
export DUCHE_SERVER_BIN="$exe"
cargo test --target-dir "$target_dir" -p nemesis-server --test ice_network -- --nocapture
cargo test --target-dir "$target_dir" -p duche-mock -- --nocapture
