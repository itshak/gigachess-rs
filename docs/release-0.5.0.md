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
