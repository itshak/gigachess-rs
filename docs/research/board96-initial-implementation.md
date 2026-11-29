# Board96 v1 initial implementation

Candidate branch feat/shared-native-board-96; originally numbered 0.3.0, intended release version 0.2.1.
Native Board size/offset compile-time assertions; actual layout unchanged.
Checked explicit LE codec, zero padding and inactive rook metadata, validated
piece masks, kings, EP, rights, clocks, checkers and Polyglot, plus direct
Board96Fields import with recomputed caches. No unsafe raw memory exposure.
Clock overflow now saturates at u16::MAX; previous fullmove uses spare Undo
padding so exact reversal works even at saturation. FEN X-FEN parsing
correctly selects nonstandard rook when the conventional square lacks one;
rendering names a nonouter original rook explicitly. Tests pass locally.
Shared fixtures: 19 rows, SHA256
28f22d9e08aed6a758ae8e57a18a2f2598100464d158bab342fa3faf375e7b36.
JS independently matches every before/after byte. Local oracle comparison
checks 5362 roots, all generated moves and null when legal, exact resulting
bytes. Further CI, benchmark selection, app migration and publication pending.

## Corrected matrix 46287944560

All five runners passed complete release tests and paired native benchmark.
Windows fixture LF normalization and source-only baseline checkout fixed
two CI-only failures. Checked binary decode vs FEN ranges 6.66–10.56x
across five OS/arch configurations. Raw evidence is under
benchmarks/board96-results/run-46287944560. Native lane performance is
generally near baseline; macOS make/undo (0.939x) and movegen (0.945x)
exceed the 5% regression budget in that sample, so repeat/confirm before
final acceptance. No claim of universally unchanged native performance.
CBVault candidate fce5ba4 all public workspace CI 5/5 passed; BlindBase
staging bd264a3e all 12 isolated codec tests passed, full app pending.

### Independent repeat matrix (46296001537)

All five runner jobs passed correctness again. Median-of-two paired timings
showed board96 decode 6.62–8.24x faster than FEN parsing on the five hosts.
The native timing matrix remains noisy: macOS movegen 0.843x and checked
replay 0.721x; Windows x64 trusted replay 0.687x; Ubuntu x64 FEN parse
0.884x. These are observed candidate/baseline throughput ratios, not
claims of regressions proven causal by the codec. They must not be
described as an unconditional performance improvement. Raw paired samples,
test logs and environment metadata are archived under
`benchmarks/board96-results/run-46296001537`.
