## 1. Implementation and verification

- [ ] 1.1 Scan delimiters and line comments in the main line and nested variations. Recognize complete result and castle spellings before consuming numeric move-number prefixes. Reject truncation or document the accepted relaxed grammar. Retain borrowed byte ranges on the hot path.
- [ ] 1.2 Exercise e4{book}, e4$1, nested RAV with semicolon comment containing a parenthesis, both castle sides and numeric results. Check exact error ply for malformed boundaries.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
