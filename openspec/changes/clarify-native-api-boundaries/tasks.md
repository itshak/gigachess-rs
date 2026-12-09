## 1. Implementation and verification

- [ ] 1.1 Document and classify exported surfaces, provide a typed castling-right/index distinction, consolidate capacity, decide a status for experimental perft and legacy tables, and document stale cache reads and typed-start ingestion. Keep driver-native execution and statically dispatched sinks.
- [ ] 1.2 Compile an external consumer with default, no default, parallel and PEXT. Verify cargo tree contains one GigaChess type identity and rustdoc links resolve. Qualify each signature change with a real driver.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
