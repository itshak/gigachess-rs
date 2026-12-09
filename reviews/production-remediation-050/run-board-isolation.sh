#!/usr/bin/env bash
set -euo pipefail
root=$(git rev-parse --show-toplevel)
evidence=$(realpath -m "$1")
base=$(realpath "$2")
candidate=7bc0949822d3726e234fad9ef0b421fd8237826b
mkdir -p "$evidence"
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 RUSTFLAGS=""
unset CARGO_ENCODED_RUSTFLAGS || true
cd "$root"
for arm in ${ARMS:-hq dispatch}; do
    tree="$evidence/$arm-source"
    mkdir -p "$tree" "$evidence/$arm"
    git archive "$candidate" -- Cargo.toml Cargo.lock build.rs scripts src tests examples benches | tar -x -C "$tree"
    (
        cd "$tree"
        # Use an explicit Git directory only for retrieval of prior board source.
        GIT_DIR="$(git -C "$root" rev-parse --absolute-git-dir)" python3 "$root/reviews/production-remediation-050/isolate_board_changes.py" "$arm"
        export CARGO_TARGET_DIR="$evidence/$arm-target"
        cargo +1.97.1 test --locked --lib --test native_geometry_see --test independent_archive_positions --test independent_cache_oracles --test release_contract
        if [[ "$arm" == copy-child || "$arm" == grouped-child ]]; then
            cp "$root/reviews/production-remediation-050/perft_count_oracle.rs" tests/perft_count_oracle.rs
            cargo +1.97.1 test --locked --release --test perft --test chess960 --test perft_count_oracle
        fi
        cargo +1.97.1 build --locked --release --example native_board_ab --example native_geometry_ab --example native_full_witness
        cp "$CARGO_TARGET_DIR/release/examples/"{native_board_ab,native_geometry_ab,native_full_witness} "$evidence/$arm/"
    )
    diff -u "$base/candidate-source/src/board.rs" "$tree/src/board.rs" > "$evidence/$arm.diff" || test "$?" -eq 1
done
for family in board geometry; do
    comparisons=("candidate=$base/candidate")
    for arm in ${COMPARE_ARMS:-hq dispatch}; do
        comparisons+=("$arm=$evidence/$arm")
    done
    taskset -c 4 python3 "$root/reviews/production-remediation-050/local_pairs.py" "$family" "$evidence/$family-pilot.json" "${comparisons[@]}" --blocks 8
done
python3 -c 'import json,sys;print(json.dumps(json.load(open(sys.argv[1]))["results"],indent=2))' "$evidence/board-pilot.json"
