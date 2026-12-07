# GigaChess 0.4.1 — exact-candidate qualification completion

This evidence-only branch records the final exact source
d7aa8387acf9ed6e838248e6b3607b377ce652af, not a replacement source candidate.
Do not merge this documentation into the qualified commit without
requalifying the resulting commit. The release branch remains
qualification/prepublication-041 at d7aa8387.

## Qualification

Public run 47712864322 completed successfully, 7/7 jobs:
https://github.com/itshak/gigachess-rs/actions/runs/47712864322

Six-platform correctness, paired geometry and core checksums, warm
allocation measurements, independent package consumer and clean repack
all passed. The previous complete run 47710313748 used byte-identical
runtime, test and benchmark code, manifest and lockfile. The final
archive is byte-identical to an independent aiserver checkout using
Cargo 1.97.1 and has embedded VCS SHA d7aa8387acf9ed6e838248e6b3607b377ce652af.
Its SHA256 is:

c23f788e7b4e46b74d3bf1f23523b36b2322b2c737de8dcc42822e2ba9fbf2fa

All 8729 EP positions, 88960 exact-square and 711680 independent square
threshold comparisons passed. No Board96/moves2 changes or new
compatibility wrappers. The only runtime source modifications versus
published 0.4.0 are legal EP/repetition reuse and shared square SEE
enumeration. Backup removed. ChessDB canonical event ownership reviewed.

## Second-run performance

| Platform | EP / full movegen speedup | Legal square SEE threshold 0 reduction | Geometric square SEE threshold 0 reduction |
|---|---:|---:|---:|
| Linux x64 | 23.50x | 42.2% | 42.3% |
| Linux ARM64 | 33.88x | 36.7% | 35.8% |
| Windows x64 | 22.56x | 30.8% | 34.5% |
| Windows ARM64 | 33.68x | 36.3% | 35.8% |
| macOS Intel | 30.36x | 33.3% | 35.1% |
| macOS ARM64 | 28.98x | 35.6% | 36.1% |

All 48 new threshold benchmark cases improved, and all measured
warm primitive calls recorded zero allocations. The initial run also
had gains in every threshold case. These are focused synthetic/replay
microbenchmarks, not end-to-end database latency claims.

macOS four paired medians (two opposite order blocks) and two
additional same-binary controls per side:

| Workload | Intel ABBA | Intel BAAB | ARM ABBA | ARM BAAB | ARM same-binary baseline control | ARM same-binary candidate control |
|---|---:|---:|---:|---:|---:|---:|
| Movegen | -6.27% | -2.98% | +17.59% | +19.26% | +20.35% | -29.65% |
| Make/undo | -2.73% | -2.82% | -2.53% | +3.41% | +1.01% | -4.96% |
| Trusted replay | -0.36% | +1.39% | +18.06% | -3.24% | +4.97% | +2.72% |
| Checked replay | -5.05% | +0.22% | -1.23% | -3.11% | -4.65% | +5.67% |
| Perft | -0.11% | +2.80% | -4.82% | +0.25% | -0.43% | +63.20% |

Positive delta is slower. Intel's first-run +4–6.6% core slowdown
did not reproduce. ARM movegen is slower in the second-run paired
blocks, but the first run was 6.4% faster, and same-binary controls
are comparable to or larger than the measured difference. ARM trusted
replay also changes sign across blocks and runs. Across all six
repetitions per side, ARM median deltas: movegen +13.41%, make/undo
-3.39%, trusted replay -3.26%, checked replay -2.64%, perft +0.24%.
These hosted wall-clock measurements do not establish reproducible
causal core regression or strict zero-regression parity. No changes
to hot move generation/make code are present in the candidate.
Recommend acceptance with disclosed runner uncertainty rather than
speculative hot-path changes. Linux x64 second-run movegen +7.41%
included a candidate repetition 11.5% above baseline, while its first
run was +0.3%; Windows x64 checked replay +3.93% in second run,
+0.8% initially. No result checksums differ.

## Release disposition

Technical qualification complete with disclosed performance uncertainty.
No new source changes recommended. Strict OpenSpec validation passed;
all implementation/qualification items have evidence. Publication
authorization is intentionally outstanding.

Before publication:
- P0 and owner explicitly approve d7aa8387 and performance disposition.
- Owner registers crates.io Trusted Publishing for itshak/gigachess-rs,
  release.yml, crates-io-release.
- Coordinate fast-forward of main from fdd65da2 to d7aa8387, preserving
  exact SHA, then create matching v0.4.1 tag and manually dispatch with
  the successful exact qualification run. A main run is also recommended
  as documented in the release procedure.
- Owner separately approves the configured environment; verify published
  archive and index checksum through the gated workflow.

No merge, tag or publication has occurred. Registry currently contains
0.4.0 but not 0.4.1. The GitHub environment has owner reviewer itshak,
admin bypass disabled and main-only deployments. Source and evidence
are preserved independently. Rayon's optionalization and relocation of
database aggregation require a separate coordinated breaking minor,
not 0.4.1.
