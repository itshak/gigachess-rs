## 1. Implementation and verification

- [ ] 1.1 Test the original king square with original occupancy, test intermediate king squares with the moving king removed and the rook in its original location, then validate the destination against final occupancy. Account for stationary and swapping pieces. Keep king-to-initial-rook encoding.
- [ ] 1.2 Duplicate the exception on Black’s home rank and in the JS mirror. Enumerate starting, crossing, destination and stationary-king cases against an independent oracle.
- [ ] 1.3 Run applicable cargo test --locked in debug and release, both default and all features, on hosted runners. Compare exact emitted state, move words and keys against shared golden fixtures.
- [ ] 1.4 Run the applicable paired cargo benchmark workload and attach source revisions, toolchain, raw samples and per-platform confidence intervals.
