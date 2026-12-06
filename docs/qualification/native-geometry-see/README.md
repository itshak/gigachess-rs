# Qualification supplements (evidence branch only)

Product candidate: 8ff8e36cc9e3995f1bc9e9428cf3b0a98b28321c.
Baseline: fdd65da2f44cd65798faf22341f8a1ae47d26976.
No product source changes are made in this branch.

## Independent expanded local checks
Build the candidate with `cargo build --locked --release --lib`, then compile the standalone program in this directory with `rustc --edition=2021 -O -C panic=abort extra_qualification.rs --extern gigachess=<candidate release rlib> -L dependency=<candidate target/release/deps>`. Use the exact matching rlib for that build. Run the program. It validates all 4096 line pairs, checks pin and single-blocker relations using independent coordinate stepping, verifies legal capture origins against move generation, instruments warmed heap allocations, and probes dense exchanges including both exact and threshold queries. The local log is a supplementary correctness and latency observation under shared host load, not cross-platform performance acceptance.

## Focused public performance confirmation
The original ABBA measurements exposed runner drift on macOS and Windows ARM64. This follow-up compiles both immutable product revisions with identical harnesses and pinned toolchain. It measures one workload at a time, rotates the ordering across three blocks, performs ABBA plus same-binary AAAA controls, and records every sample and checksum. Threshold measurements compare exact and null-window predicates using the same candidate executable. A median paired ratio above 1.03 or a same-binary control with more than 3% drift is flagged for human review, not silently excluded. Both rules are predeclared screening criteria, not proof of a regression or an equivalence bound.
