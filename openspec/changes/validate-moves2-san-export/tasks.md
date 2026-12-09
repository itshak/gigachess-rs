## 1. Implementation and verification

- [ ] 1.1 Reject a nonempty chunks_exact remainder with its ply index. Validate and advance once on the current board, retain the pre-move board for the SAN body and read the suffix from the coherent post-move board. Construct owned error strings lazily.
- [ ] 1.2 Cover odd suffix after a valid word, zero-length input, invalid geometry, null in check, black-to-move starts and Chess960. Compare exact output to the existing split SAN oracle.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
