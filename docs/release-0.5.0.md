# GigaChess 0.5.0 — release candidate

Current registry version: 0.4.1. Proposed version: 0.5.0.
This is a breaking API and feature release, not a new Board96 format.

## Release notes

Validated square construction and private MoveList storage close public
input safety defects; checked move-sink capacity and explicit BMI2
target-feature handling protect native generation. Logical Board equality
and refresh_caches establish the cache transition contract. Default
dependencies are serial, with opt-in Rayon. Existing valid Board96 and
moves2 payloads remain compatible. See migration and cache-contract.

## Evidence and release hold

- Source correctness d7a3fbed: [48316549114](https://github.com/itshak/gigachess-rs/actions/runs/48316549114), 3/3 passed.
- Previous exact source 278887b2:
  [48317131151](https://github.com/itshak/gigachess-rs/actions/runs/48317131151)
  five platform jobs and package passed; Apple Silicon cancelled.
  Package name gigachess-0.5.0.crate, despite historical 0.4.2 artifact
  label. SHA256 9f5a910e45083f51d860bcfac1242afd5bb9f388cd2033ad3c52c79883b35d2c.
  This is NOT the final archive. All subsequent edits require requalification.
- Prior benchmark job success established output parity, not timing
  acceptance. Observed adverse median ratios include Linux ARM64 trusted
  replay 1.0701, Linux x64 movegen 1.0733, Intel Mac trusted replay 1.094,
  Windows x64 ordinary SEE moves 1.2549. These point estimates do not
  establish causality or statistical significance.
- Final paired matrix must retain per-workload A/A, randomized A/B,
  exact signatures, latency confidence intervals, and allocation gates.
  No compensating gains or waived adverse cells. Resolve verified
  regressions and record inconclusive cells without calling them proven
  improvements.
- Final source safety audit, actual archive consumer, minimum supported
  Rust version and feature graph must be qualified; no API freeze yet.

No publication, tag or package upload is authorized by this file.


## Independent final review

The 35aa4270 candidate failed the strict performance gate. Independent
review independently recomputed 115 timing cells, with 40 adverse flags;
no release acceptance. See reviews/final-independent-050/findings.json
and the associated OpenSpec proposals. Source fixes for GC050-001 through
GC050-007 are staged, including checked Chess960 castling, FEN metadata
validation, malformed moves2 rejection and movetext delimiter handling.
Tests retain the independent witnesses and exact cache/wire oracles.
The default and PEXT comparisons remain required. No release claim.


The final release gate now explicitly measures both default magic and
PEXT-enabled builds on six platforms (including fallback on ARM).
Apple Silicon uses the macos-26 runner. The release workflow requires
all twelve matching timing receipts and the exact package job.


Full native output witness: independent [48358147080](https://github.com/itshak/gigachess-rs/actions/runs/48358147080)
passed both Magic and PEXT on Linux x64 (35,445 exact output lines,
including FEN, Board96, legal moves, geometry, SEE, move events and
make/undo). The final workflow now requires this untimed comparison
in every platform/backend job in addition to existing timed signatures
and defect-specific tests. This is not a timing waiver.


Recovered original review implementation: exact source 7bc09498, hosted
correctness [48398658538](https://github.com/itshak/gigachess-rs/actions/runs/48398658538)
passed all three operating systems. The associated
[48398661430](https://github.com/itshak/gigachess-rs/actions/runs/48398661430)
performance matrix established substantial geometry and sampled-SEE gains,
but perft and other core latency regressions remain unresolved. The final
candidate is not approved for publication. Local diagnostic profiling is
permitted; the complete hosted gate remains mandatory.

Before release the actual crate archive must additionally pass all-feature
rustdoc with broken intra-doc links denied, all-feature doctests and
all-target compilation. The existing archive reproduction, MSRV consumer
and dependency graph checks are retained.


The next integrated candidate restores the previously measured public/private
move-generation dispatch boundaries while retaining the recovered geometry,
SEE, singleton-slider, statistics and streaming-codec changes. The
same-source hosted PEXT comparison (48403094231) established a 13.76%
perft improvement and passed all 23 diagnostic cells; ARM64 improved perft
11.28% but flagged checked replay. This is a candidate selection, not a
claim of release acceptance. The full checked perft count oracle is now a
permanent integration test, covering special moves and parent immutability.
The alternative disposable-child implementations passed correctness but
were slower locally and are not selected.
