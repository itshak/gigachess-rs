## 1. Implementation and verification

- [ ] 1.1 Share structural metadata checks after placement and before cache derivation. An EP target needs an empty destination, correct rank and opposing pawn behind it. Do not require an adjacent capturer. Validate active rook and king home rank for each side. Preserve explicitly relaxed analysis behavior with documented admission rules.
- [ ] 1.2 Pair each invalid FEN with its direct field representation. Keep legal EP without a capturer, pinned EP and valid exceptional Chess960 rights in shared golden fixtures.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
