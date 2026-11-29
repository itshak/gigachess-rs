# Tasks

## 1. Consolidated prior evidence
- [x] Audit JS v0.5..0.6 vs Rust 0.1.11 and pin six implementations in standalone harness.
- [x] Add fixed perft, normalized seeded and Lichess300 corpora, Chess960, Polyglot/repetition lanes; initial and expanded six-runner CI (45763305461, 45764176187).
- [x] Implement/test startpos template, paired A/B, release tests; run initial 26 counterbalanced experiments and preserve raw evidence.
- [x] Prior hardening recorded: repetition key, FEN side/arity/king legality, explicit illegal analysis FEN API, corrected fixtures, EP/Polyglot/moves2/castling regressions, shared contract, historical full tests and golden-vector parity.
- [x] Prior perft work recorded: Rust cached checkers/split pins, additive perft_reuse, reference perft, optimized nine-round comparison; JS-specific experiments historically recorded.
- [x] Reconfirm all prior fixes are present in the selected production tree; reconcile main and optimization branches, not merely trust historical checkmarks.

## 2. Finish bounded performance research
- [x] Fetch final round 42/43 and corrected replay CI results/artifacts; record failures or missing data, verify exact SHA and feature lists, distinguish historical peak and repeat.
- [x] Evaluate champion, quiet, sparse displacement and paired move stores using paired runs and reproducible ratios.
- [x] Compare Shakmaty 0.30.0 native checked/trusted replay on seeded and Lichess300, plus separately labeled prepared (with/without preparation), compact, batch-final-exact, per-ply keys/checkers and cost isolation.
- [x] Verify exact FEN, clocks, rights, EP, hash and checker invariants at every promised boundary; reject stale state and keep input/output contracts explicit.
- [x] If needed, run at most one extra replay-only batch of up to three targeted variants; report targets, gains and residual deficits; stop micro-optimization if no repeatable gain.
- [x] Select production winner against shipped 0.1.11 and peers; justify any accepted losses and rejected variants. Do not require universal wins.
- [x] Consolidate winning code/features, remove rejected experimental shipping feature plumbing; preserve benchmark evidence and independent harness. Document any validated additive replay API and its cache/preparation rules.

## 3. Correctness and compatibility
- [x] Expand shared JS/Rust fixtures for clocks, SAN, FEN, replay and packed words, run parity; no JS implementation or version changes in this Rust release.
- [x] Fuzz random Chess960, malformed FEN and arbitrary u16 streams; validate trusted vs checked replay, first-illegal-ply error, EP, promotions, null-in-check, LIFO undo and nested board/perft ownership.
- [x] Verify differential legal moves, SAN and complete FEN versus Shakmaty and Cozy, Polyglot and FIDE key semantics, standard and Chess960 castling.
- [x] Validate perft_reuse on independent native hosts, deeper reference node counts and broader Chess960; explicitly record old JS browser UI load task as outside Rust scope.
- [x] Check public API/source compatibility and downstream BlindBase/cbvault or representative consumer builds where available; preserve packed moves2 wire and feature semantics.
- [x] Verify generic x86 runtime PEXT dispatch, non-BMI2 fallback, ARM, supported production feature combinations, allocation and memory metrics, cold start and cache-miss evidence where measurable.
- [x] Run full release workspace tests, doctests, formatting/lints as applicable and packaging checks; document any exclusions and fix failures.

## 4. Final benchmark and release candidate
- [x] Repeat original strict 522-case matrix with final production config and 0.1.11 baseline; six environments (Linux portable/native/PEXT/ARM, macOS, Windows), paired repeats, raw artifacts and metadata; retain separate cold/matched-output lanes.
- [x] Run pinned vs_libraries and relevant codec/perft workloads; assess chessie/owlchess license and relevance or explicitly defer; no misleading comparisons.
- [x] Report material regressions and variance, memory/allocation, cold and warm results; accept only justified trade-offs, not hidden regressions.
- [x] Update Cargo.toml and tracked Cargo.lock(s) to 0.2.0 where applicable; check dependency/MSRV and package metadata.
- [ ] Rewrite README opening/headline and GitHub About description with confident, marketing-oriented positioning ("one of the fastest" / "benchmark-leading"), validated win percentage and prominent strongest gains; scope all quantitative claims to the actual final production matrix.
- [x] Publish complete README workload comparison tables for every eligible pinned competitor, including losses/ties, actual winning competitor, unsupported/missing cases and readable numeric values. Explicitly show trusted replay, snapshot and other remaining weak cases; include six-platform summaries and separate comparison with 0.1.11.
- [x] Publish versioned full strict scenario-level benchmark report (all 522 cases, including losses and ties), repeated raw data, methodology and reproduction commands; link prominently from README. Separately report cold, allocation/memory and equivalent-output replay with preparation/conversion/cache caveats and variation.
- [ ] Audit all headline percentages, speedups, table leaders and ratios against final artifacts; distinguish historical peaks from released results, verify denominators, and avoid unsupported universal claims. Confirm actual GitHub About description was changed and matches README and crate metadata.
- [x] Update changelog, migration/API docs, accessible benchmark graphics/alt text, release process and docs.rs readiness using final reproducible evidence; preserve MIT and attribution.
- [x] Run openspec validate finalize-rust-v0.2.0 --strict and final release CI; cargo publish --dry-run --locked with appropriate supported features.
- [x] Present release readiness and unresolved non-blocking research; obtain maintainer approval for actual publish if not already granted.
- [x] Sync normative specs and archive the completed consolidated change; ensure no superseded active change remains; review and merge validated release to main. (PR #45 merged at e95637db.)
- [x] After authorization, verify version/tag unused, tag v0.2.0 on validated main, trigger release workflow, verify GitHub Release and crates.io 0.2.0; never rewrite a published version. (Run 46253784499 succeeded; registry index confirms v0.2.0, not yanked; public GitHub Release verified.)

See [release acceptance evidence](../../../docs/research/release-0.2.0-acceptance.md). README and crate metadata are updated; About edit is blocked by GitHub API authorization. The publication task is verified: both the registry version and public GitHub Release exist.
