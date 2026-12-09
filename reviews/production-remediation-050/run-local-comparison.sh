#!/usr/bin/env bash
# Reproduce the first local comparison without modifying the source worktree.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
evidence=$(realpath -m "$1")
candidate=${2:-$(git rev-parse HEAD)}
mkdir -p "$evidence"
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
export RUSTFLAGS=""
unset CARGO_ENCODED_RUSTFLAGS || true
cd "$root"
printf 'published %s\ncontrol %s\ncandidate %s\n' d7aa8387acf9ed6e838248e6b3607b377ce652af a4e5b5e7e33a4f63ed13910e25bde5fdeb7592b8 "$candidate" > "$evidence/revisions.txt"
rustc +1.97.1 -vV > "$evidence/compiler.txt"
lscpu > "$evidence/cpu.txt"
while read -r arm sha; do
    # Distinct output roots are essential: same-version path crates may reuse stale fingerprints.
    export CARGO_TARGET_DIR="$evidence/$arm-target"
    tree="$evidence/$arm-source"
    mkdir -p "$tree" "$evidence/$arm"
    git archive "$sha" -- Cargo.toml Cargo.lock build.rs scripts src tests examples benches | tar -x -C "$tree"
    cp examples/native_board_ab.rs examples/native_geometry_ab.rs examples/native_full_witness.rs "$tree/examples/"
    cp reviews/production-remediation-050/see_material_witness.rs "$tree/examples/"
    cp reviews/production-remediation-050/stats_memory.rs "$tree/examples/"
    if [[ "$arm" == candidate ]]; then
        cp reviews/production-remediation-050/corpus_current.rs "$tree/examples/stats_corpus.rs"
    else
        cp reviews/final-independent-050/corpus/main.rs "$tree/examples/stats_corpus.rs"
    fi
    (
        cd "$tree"
        cargo +1.97.1 build --locked --release --example native_board_ab --example native_geometry_ab --example native_full_witness --example see_material_witness --example stats_memory --example stats_corpus
        cp "$CARGO_TARGET_DIR/release/examples/"{native_board_ab,native_geometry_ab,native_full_witness,see_material_witness,stats_memory,stats_corpus} "$evidence/$arm/"
    )
    echo "=== $arm memory"
    "$evidence/$arm/stats_memory" | tee "$evidence/$arm/memory.txt"
    sha256sum "$evidence/$arm/"{native_board_ab,native_geometry_ab,native_full_witness} > "$evidence/$arm/binaries.sha256"
done < "$evidence/revisions.txt"

(
    cd "$evidence"
    candidate/stats_corpus prepare
    for arm in published control candidate; do
        "$arm/stats_corpus" exact > "$arm/corpus.txt"
        "$arm/see_material_witness" > "$arm/material.txt"
    done
    cmp published/corpus.txt candidate/corpus.txt
    cmp control/corpus.txt candidate/corpus.txt
    cmp published/material.txt candidate/material.txt
    cmp control/material.txt candidate/material.txt
    wc -l */corpus.txt */material.txt
    sha256sum */corpus.txt */material.txt
)
# Pilot timings on a fixed logical CPU; these do not replace hosted release
# qualification. Record all paired blocks and A/A.
for family in board geometry; do
    taskset -c 4 python3 "$root/reviews/production-remediation-050/local_pairs.py" "$family" "$evidence/$family-pilot.json" \
        "published=$evidence/published" "control=$evidence/control" "candidate=$evidence/candidate" --blocks 8
done
python3 - "$evidence" <<'REPORT'
import json,pathlib,sys
p=pathlib.Path(sys.argv[1])
for name in ("board","geometry"):
    j=json.loads((p/f"{name}-pilot.json").read_text())
    for cell, v in j["results"]["candidate"].items():
        print(name,cell,"candidate/published",*[round(x,6) for x in v])
    for cell, v in j["results"]["control"].items():
        print(name,cell,"control/published",*[round(x,6) for x in v])
REPORT
