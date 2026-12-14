#!/usr/bin/env bash
set -euo pipefail
source_dir=$1
target_dir=$2
probe=$3
out=$4
mkdir -p "$source_dir/examples"
dest="$source_dir/examples/independent_hash_probe.rs"
test ! -e "$dest"
cp "$probe" "$dest"
trap 'rm -- "$dest"' EXIT
CARGO_TARGET_DIR="$target_dir" cargo build --manifest-path "$source_dir/Cargo.toml" --locked --release --example independent_hash_probe
cp "$target_dir/release/examples/independent_hash_probe" "$out"
