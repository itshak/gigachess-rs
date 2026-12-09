## 1. Implementation and verification

- [ ] 1.1 Parse once before the sequential or Rayon fold and copy the 96-byte immutable board per game. Reuse the existing per-game legality and statistics logic. Add a typed-start entry if consumers need variant-preserving input. Preserve empty output on a malformed start for the existing entry.
- [ ] 1.2 Run the independent paired short-game study, longer varied games, true serial and multi-worker workloads. Measure allocation, peak memory and binary size independently.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
