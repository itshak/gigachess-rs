# v0.2.0 release acceptance

Source under test: e18007e290c3de77d250a5bf1877efc8a6d3f687. Subsequent
release edits add documentation, package metadata and regression tests only,
not production kernels or dependencies. Final source is the same as that
measured in [CI 46241520619](https://github.com/itshak/gigachess-rs/actions/runs/46241520619).

## Verified gates

- Six paired ABBA environments and production-features job passed, including
  default/no-default, PEXT, SIMD, all features, clippy, cargo doc, publish dry-run,
  and vs_libraries/codec/perft benchmark smoke.
- 488 strict wins, 1 tie, 33 losses; 468 practical wins, 34 within 3%, 20 losses
  outside the band. 502/522 cases improve versus v0.1.11 (one tied, 19 slower);
  ten baseline regressions outside the 3% band. All rows and raw artifacts:
  [release matrix](../../benchmarks/competitive/results/release-0.2.0/README.md).
- 300 CC0 mainlines: 18,954 positions, 400,000+ legal SAN/move/undo
  transitions, independent Shakmaty oracle and per-ply complete FEN, Polyglot,
  repetition. Exhaustive 960 backranks plus stripped castling, both engines;
  random standard/960 move, undo, null, and cache properties, arbitrary packed
  words exhaustively checked in three positions. Harness validates supported
  peer outputs including Cozy-Chess; it is not a claim of SAN support in Cozy.
- Existing JS v0.6.0 checkout f700465: byte-identical existing golden
  position-keys and moves2 fixtures and maintenance-regression suite passed.
  Added 19 shared per-move state vectors, including clocks, SAN, exact FEN,
  castling, EP, underpromotion, checkmate, Polyglot, checked and trusted replay,
  and undo. Regenerate with node scripts/js-release-fixtures.mjs PATH_TO_JS.
  Rust release_contract 4/4 passed. JS source and version not modified.
- Deep reference perft: all six ignored depth-5/6 cases passed locally in
  release mode, plus 11 ordinary perft tests, including independent
  perft_reuse on all six CI platforms. Browser/UI-load work is JS-only.
- cbvault and cbvault-chess 0.3.0 cargo check passed in isolated copied
  source workspace with path dependency pointing at v0.2.0. No downstream
  working tree or lockfile modified. Exported Rust symbol-name inventory
  checked against v0.1.11: no removed names. This is not an exhaustive ABI
  guarantee; full BlindBase desktop build deferred to its upgrade.
- Non-BMI2 aiserver: generic x86 PEXT-enabled exhaustive relevant slider
  blockers, depth-scoped perft parity and allocation test passed. BMI2 CI
  tests covered the native PEXT and generic feature path.
- Counting allocator: warmed legal move materialization/count, perft(2),
  full make/unmake on standard, promotion+EP and Chess960, 100 iterations,
  zero allocations. Cold and allocating string/batch APIs are not included.
  Board size 96 bytes on all six environments; no hardware cache-miss
  measurement available. Feature/dependency contract unchanged.
- Pinned benchmark smoke passed; chessie/owlchess comparison explicitly
  deferred as no equivalent pinned lane was added; no claims about them.
  Existing deep tests requiring the user's licensed ChessBase corpus remain
  ignored by design.

## Accepted performance trade-offs

Portable promotion materialization is 0.831x versus baseline and 1.072x
versus fastest peer; it reproduces across the two CI repeats (1.003x spread).
The promotion emission loop itself is unchanged from v0.1.11. The surrounding
movegen/pair-store kernels and board layout changed, so the precise
microarchitectural attribution is not isolated. Portable move materialization
geomean 0.95x vs baseline, but 30/30 pairwise peer wins, while global
materialization is 1.16x vs baseline, 36/36 strict wins and full perft is 2.55x
vs baseline. Accept the localized throughput trade-off rather than invalidate
the validated combined release for another broad experiment. See all ten
regressions in REPORT.md; 502/522 scenarios improve. Native trusted replay
still loses to Shakmaty on eight cases (different native input and cache
contracts); matched per-ply keys/checkers are 3.12x faster in the measured
12-case lane, and native trusted replay is 1.99x faster than v0.1.11.

## Outstanding administrative item

The GitHub About description could not be edited: the installed GitHub
connector has no repository metadata mutation and the server's GitHub CLI
authentication returns 401. Current About still says "The fastest chess engine
and move generator in Rust"; replacement recommended:
"Benchmark-leading MIT Rust chess library — 93.5% wins across 522 tested
scenarios, Chess960, PEXT/magic bitboards, Polyglot and compact 16-bit replay."
README and crate description are updated. This is a documented administrative
exception, not a completed OpenSpec requirement or a correctness blocker.

## Published release

Tag v0.2.0 points to e95637db2fa7981a3e094c806b36b954278705a1.
[Release workflow 46253784499](https://github.com/itshak/gigachess-rs/actions/runs/46253784499) passed all tests, dry run, publish and release creation.
[crates.io 0.2.0](https://crates.io/crates/gigachess/0.2.0) verified in registry index, not yanked; SHA-256 527627e142a0a7168c32da5f7d62073269f4918e09a0bd39a1e82af1051b2f97.
[GitHub Release](https://github.com/itshak/gigachess-rs/releases/tag/v0.2.0) verified public, non-prerelease.
