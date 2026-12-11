# SEE terminal-node qualification

**Hold for the zero-regression objective.** Candidate `e05d93d34051abf22632b8b9377b3c5a1a94854a` returns zero when the exchange has no available recapture. Ordinary move SEE took 17.5–40.6% less time than 0.4.1 across twelve platform/backend combinations. Promotion move SEE took 23.1–38.6% less time. No SEE cell triggered the strict gate.

Across the entire matrix, 20 of 276 cells were adverse and 44 were inconclusive. The prior candidate had 21 adverse cells and the tagged release had 26 in separate runs. The largest remaining adverse medians were Linux x64 PEXT trusted replay (+11.72%), Linux ARM64 Magic validated capture events (+10.27%), and Apple Silicon PEXT-feature fallback FEN rendering (+6.88%). The Apple Silicon Magic job initially failed to acquire a runner. Its targeted retry passed. All twelve witness files match across 35,445 lines; correctness CI and archive verification passed. See [all timing cells](see-matrix.tsv), [qualification](https://github.com/itshak/gigachess-rs/actions/runs/48679629854) and [correctness CI](https://github.com/itshak/gigachess-rs/actions/runs/48679623119).

The direct parent comparison on the M1 Max reduced ordinary move SEE latency by 15.1%. On local Linux x64 the same change reduced ordinary move SEE by 2.3% but increased complex move SEE by 3.2%. The hosted matrix uses 0.4.1 as its reference, so those are different comparisons.

A second experiment reused the moving side when decoding the source piece for validated events. Compared directly to the SEE candidate, the hosted ARM64 event ratio was 0.9658 [0.9636, 0.9719]. Sampled SEE regressed 0.50% and square en-passant SEE regressed 0.62%. The x64 event interval included parity. Keep this experiment isolated. [Hosted probe](https://github.com/itshak/gigachess-rs/actions/runs/48720704472)

The separate checked-replay attack mask experiment reduced median checked replay latency 0.55% on local Linux but did not establish an improvement on the Mac. The pinned 30-block Mac repeat of the earlier undo experiment also spanned parity. The JSON receipts retain A/A controls and raw blocks.
