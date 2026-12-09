## 1. Implementation and verification

- [ ] 1.1 Map each credited adaptation to a revision and actual license, ship required upstream notices, make example inclusions explicit, and declare the tested consumer MSRV. Verify normalized manifest and archive contents after packaging.
- [ ] 1.2 Check every source attribution and fixture, compile all retained targets, verify rustdoc and MSRV and run the exact-hash dry-run after qualification passes.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
