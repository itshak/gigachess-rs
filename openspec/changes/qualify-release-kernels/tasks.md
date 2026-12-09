## 1. Implementation and verification

- [ ] 1.1 Keep the existing per-cell gate. Add an untimed ordered-output oracle and a materialization benchmark with externally observable contents. Isolate a single source change per experiment, archive disassembly, exact flags and CPU, and evaluate independent runners and A/A drift.
- [ ] 1.2 Repeat all adverse rows for both published and RC controls. Include checker-only hash work, count versus materialized output, SEE input-plane extraction and code layout controls individually.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
