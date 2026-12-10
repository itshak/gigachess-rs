# GigaChess post-0.5.0 qualification

Candidate `3cf15755aa84d150be08dfa9af09cb0150520862`. The strict matrix compared this source with published 0.4.1. The separate corpus study compared the same candidate with the 0.5.0 tag.

Correctness CI passed on all three operating systems and the package job passed. Each of the twelve timing jobs produced the same 35,445-line witness (SHA-256 `6b8ae62bf4cc94d53e3bea7d1d0e667546fac8109a1a1793983fb5554057957d`). The candidate produced 21 adverse cells, 40 inconclusive cells and 18 A/A drift observations. Eight adverse platform/backend/workload combinations also appeared in the tagged release. The package checksum is `2d591eb3c0b74d07c45e7f1465240a55f1dcbc86a948c775ca676ebccffa986f`.

Windows x64 PEXT checked replay measured +10.96% versus 0.4.1 in the release gate. In the separate matched run versus tagged 0.5.0 it measured +0.18% with an interval spanning parity (−0.21% to +0.31%). Those two runs do not establish a causal cost for the SAN or FEN changes.

## Blocking timing results

| Platform and backend | Workload | Median slowdown | 95% interval | Also flagged for 0.5.0 |
|---|---|---:|---:|---|
| windows-2025-pext | checked-replay | 10.96% | 10.03% to 11.37% | no |
| macos-15-intel-pext | trusted-replay | 7.17% | 5.02% to 9.97% | yes |
| windows-2025-pext | trusted-replay | 6.15% | 4.84% to 9.05% | no |
| macos-26-magic | see-replay-exact-ge-zero | 4.30% | 2.27% to 4.86% | no |
| ubuntu-24.04-magic | movegen | 3.95% | 0.69% to 8.78% | no |
| windows-2025-magic | make-undo | 3.93% | 3.27% to 4.74% | no |
| macos-26-magic | see-replay-threshold-ge-zero | 3.36% | 0.14% to 4.51% | no |
| macos-26-magic | see-replay-captures | 3.01% | 2.53% to 4.07% | no |
| macos-26-pext | see-replay-captures | 2.98% | 0.27% to 5.46% | no |
| windows-11-arm-magic | render-fen | 1.94% | 1.83% to 2.17% | yes |
| macos-15-intel-pext | perft | 1.61% | 0.33% to 3.98% | no |
| ubuntu-24.04-arm-pext | make-undo | 1.01% | 0.77% to 1.17% | yes |
| ubuntu-24.04-arm-magic | make-undo | 0.97% | 0.86% to 1.20% | yes |
| windows-2025-pext | make-undo | 0.94% | 0.58% to 1.43% | no |
| windows-11-arm-pext | make-undo | 0.82% | 0.26% to 1.45% | yes |
| windows-2025-magic | movegen | 0.80% | 0.29% to 1.53% | no |
| windows-2025-pext | movegen | 0.73% | 0.13% to 1.26% | no |
| windows-11-arm-pext | checked-replay | 0.31% | 0.03% to 0.52% | no |
| ubuntu-24.04-pext | perft | 0.31% | 0.08% to 0.50% | yes |
| ubuntu-24.04-arm-magic | perft | 0.10% | 0.04% to 0.17% | yes |
| ubuntu-24.04-arm-pext | perft | 0.09% | 0.03% to 0.16% | yes |

## Real-game corpus versus tagged 0.5.0

Percentages are changes in latency. Each row uses one or four workers for both binaries.

| Platform and backend | Workers | Parse movetext | Hash movetext |
|---|---:|---:|---:|
| macos-15-intel-pext | 1 | -18.02% [-21.45%, -5.38%] | -9.67% [-17.57%, -2.46%] |
| macos-15-intel-pext | 4 | -20.77% [-25.98%, -10.01%] | -11.34% [-19.28%, -8.94%] |
| macos-26-magic | 1 | -9.24% [-18.81%, -2.51%] | -4.69% [-22.53%, +4.09%] |
| macos-26-magic | 4 | -4.45% [-8.83%, +0.31%] | -8.41% [-14.68%, +1.55%] |
| ubuntu-24.04-arm-magic | 1 | -12.12% [-12.42%, -11.98%] | -11.57% [-11.98%, -11.48%] |
| ubuntu-24.04-arm-magic | 4 | -12.23% [-12.66%, -11.93%] | -11.11% [-11.54%, -10.92%] |
| ubuntu-24.04-magic | 1 | -11.22% [-11.69%, -10.83%] | -10.91% [-11.26%, -9.62%] |
| ubuntu-24.04-magic | 4 | -11.12% [-11.54%, -10.79%] | -10.27% [-11.38%, -9.86%] |
| ubuntu-24.04-pext | 1 | -13.26% [-13.42%, -13.05%] | -13.29% [-13.53%, -13.21%] |
| ubuntu-24.04-pext | 4 | -13.05% [-13.46%, -12.87%] | -13.33% [-13.39%, -12.84%] |
| windows-2025-pext | 1 | -9.95% [-11.06%, -9.54%] | -10.55% [-11.88%, -9.09%] |
| windows-2025-pext | 4 | -10.19% [-10.80%, -9.47%] | -10.91% [-11.84%, -9.01%] |

[Full strict matrix](https://github.com/itshak/gigachess-rs/actions/runs/48470027498) · [Corpus comparison](https://github.com/itshak/gigachess-rs/actions/runs/48470024035) · [Correctness CI](https://github.com/itshak/gigachess-rs/actions/runs/48470022831)

## Follow-up make/undo experiment

The isolated patch replaces a known-color piece-code lookup followed by modulo six with the role lookup the board already provides. Full-output witnesses matched. On Linux x64 (Rust 1.97.1, 16 randomized blocks), make/undo improved 0.85% but checked replay regressed 0.52% (95% interval +0.16% to +0.83%). The M1 Max screening run (Rust 1.98.0, 12 blocks) put make/undo 5.48% slower (interval +1.81% to +11.17%). Keep this patch out of the candidate. The experiment patch and per-block JSON files accompany this report.
