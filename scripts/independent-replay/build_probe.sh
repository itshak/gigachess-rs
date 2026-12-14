#!/usr/bin/env bash
set -euo pipefail
source_dir=$1
target_dir=$2
probe=$3
out=$4
CARGO_TARGET_DIR="$target_dir" cargo build --manifest-path "$source_dir/Cargo.toml" --locked --release --lib
rustc --edition=2021 -C opt-level=3 -C lto=fat -C codegen-units=1 -C panic=abort \
  --extern "gigachess=$target_dir/release/libgigachess.rlib" \
  -L "dependency=$target_dir/release/deps" "$probe" -o "$out"
