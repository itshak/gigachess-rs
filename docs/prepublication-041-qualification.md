# GigaChess 0.4.1 independent qualification receipt

This receipt records the source checkpoint
942596ae0aab3c64a4d30535acfbaad360405fad and its complete public run
https://github.com/itshak/gigachess-rs/actions/runs/47710313748.
The follow-up modifies release controls and documentation only; the
candidate runtime, tests, examples, Cargo manifest and lock remain
byte-identical to that checkpoint. Its exact source still requires its own
successful six-platform and package jobs.

The published 0.4.0 archive was independently downloaded and compared
with the public registry index. SHA-256
9dd7cb25cd7a6c8478df4c503db1f05bde5679c2179effe28cfd28f8b5929624
matches the index and its embedded source commit is
ad4d70bff2353e1bcab69f8e34681b4986f2a7ba, the benchmark baseline.
0.4.1 was absent from the registry at verification.

## Correctness

All six platform jobs and independent package consumer passed.
Independent legal EP oracle: 8729 positions, 5850 with a raw EP target,
506 with legal EP. Independent unpruned mailbox SEE: 139 positions,
88960 exact comparisons, 711680 threshold comparisons, 3585 admissible
capture cases, 542 negative and 85375 absent. Both modes, five material
value configurations, both promotion directions, extreme thresholds,
pinned EP and check evasions. Existing variant/events test: 28447
make/unmake comparisons. All original regression tests also passed.
Board96/moves2 remain unchanged.

## Performance

Results are average of two seven-sample medians in an ABBA order on
each public runner. No cross-machine absolute-time comparisons.

| Runner | Movegen | Make/undo | Trusted replay | Checked replay | FEN parse | FEN render | Perft | Legal EP speedup | Legal SEE >=0 reduction |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Linux x64 | +0.3% | +1.0% | -0.3% | -0.3% | -0.5% | +0.1% | +0.8% | 32.85x | 42.1% |
| Linux ARM64 | -0.4% | -0.1% | -0.7% | -0.1% | 0.0% | -0.3% | +0.3% | 33.74x | 36.6% |
| Windows x64 | -0.8% | +0.3% | -0.3% | +0.8% | -3.0% | +4.2% | +1.0% | 19.71x | 66.4% |
| Windows ARM64 | +0.7% | -1.4% | -0.1% | -0.2% | -0.1% | +0.2% | -0.1% | 33.15x | 36.0% |
| macOS Intel | +4.1% | +5.4% | +6.3% | +5.4% | +3.0% | +2.9% | +6.6% | 31.09x | 36.1% |
| macOS ARM64 | -6.4% | -15.3% | -14.9% | -9.3% | -1.8% | -11.0% | -5.6% | 28.32x | 35.6% |

Negative latency delta is faster. EP compares 433 EP-target boards
against full legal move generation; SEE compares 364 capture-target
queries at four thresholds in each mode. All 48 threshold comparisons
across the six runners improved (22.6–66.4% reductions); all measured
warm EP/SEE calls counted zero allocations and all checksums matched.
The independent local aiserver probe also passed with zero allocations.

All core and geometry result checksums match the published baseline.
The ARM Mac same-binary trusted replay medians drifted 29.2%, and Intel
showed smaller but consistently slower candidate core medians in this
first run. Do not interpret either as conclusive performance parity or
regression without the repeat controls; the follow-up runs reversed
ordering and same-binary controls. Linux x64's exact per-move SEE
capture workload was 3.5% slower and individual tiny SEE cases varied;
the new square threshold path is consistently beneficial.

## Package and publication

The 942596ae verified package SHA-256 is
9ff0ead9e7260682fe5be73ac28a4e21aae50430d4f2bdfa3201b9efaef597fa.
Its embedded VCS source matches the candidate. This digest is for that
checkpoint only, not the documentation/workflow follow-up.

GitHub environment crates-io-release has the itshak required reviewer,
no admin bypass, and main-only branch policy. The owner must register
the matching crates.io Trusted Publisher and explicitly authorize with
P0 before release; no registry authentication or release dispatch has
occurred. Main was still the ancestor fdd65da2 (0.3.1), so a coordinated
fast-forward to the accepted candidate is needed before publication.
No tag or production dependency was changed.
