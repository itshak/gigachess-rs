# GigaChess 0.2.0 release candidate (e18007e2) versus v0.1.11

All timings are geometric means of the two ABBA run medians, divided by reported units per call. A strict win requires GigaChess to be faster than every eligible peer; exact ties are separate. The practical near-tie band is within 3% multiplicatively. N/A means no measurement, not zero or a loss. Ratios above 1 favor GigaChess. Raw medians, quantiles, runner metadata and validation logs accompany the matrix.

## Platform results

| Platform | W / T / L | >=3% wins | >=2x wins | Baseline geomean |
|---|---:|---:|---:|---:|
| macos-15-native | 80 / 0 / 7 | 79 | 14 | 1.623x |
| ubuntu-24.04-arm-native | 78 / 0 / 9 | 78 | 12 | 1.651x |
| ubuntu-24.04-native | 83 / 0 / 4 | 81 | 16 | 1.673x |
| ubuntu-24.04-pext | 80 / 1 / 6 | 74 | 17 | 1.680x |
| ubuntu-24.04-portable | 83 / 0 / 4 | 78 | 13 | 1.728x |
| windows-2025-native | 84 / 0 / 3 | 78 | 12 | 1.632x |
| ALL | 488 / 1 / 33 | 468 | 84 | 1.664x |

## Workloads: geometric mean ns per reported unit

Peer-specific means use only cases with both measurements; coverage is shown as n. Case-level values are in scenarios.tsv. Comparisons within a workload use the same operation and case.

| Workload | Giga | Baseline | shakmaty | cozy | ultra | chess | ferrum | Strict W/T/L | vs fastest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| apply_children_full | 10.736 | 22.784 | 18.844 (n=36) | 14.529 (n=36) | 53.330 (n=36) | 14.064 (n=36) | 15.984 (n=36) | 35 / 0 / 1 | 1.265x |
| chess960_materialize | 2.460 | 3.063 | 4.272 (n=12) | 3.911 (n=12) | N/A | N/A | N/A | 12 / 0 / 0 | 1.484x |
| chess960_perft_d3 | 1.630 | 2.491 | 4.420 (n=12) | 2.437 (n=12) | N/A | N/A | N/A | 12 / 0 / 0 | 1.495x |
| corpus_count | 33.001 | 38.489 | 190.149 (n=12) | 71.952 (n=12) | 44.803 (n=12) | 84.755 (n=12) | 89.464 (n=12) | 12 / 0 / 0 | 1.358x |
| corpus_materialize | 132.595 | 138.328 | 201.916 (n=12) | 183.011 (n=12) | 154.988 (n=12) | 249.714 (n=12) | 172.687 (n=12) | 12 / 0 / 0 | 1.169x |
| corpus_uci_sorted | 959.293 | 2330.181 | 1927.552 (n=12) | 2635.334 (n=12) | 1972.939 (n=12) | 2565.647 (n=12) | 1419.161 (n=12) | 12 / 0 / 0 | 1.479x |
| count | 0.947 | 1.278 | 4.201 (n=36) | 1.720 (n=36) | 1.618 (n=36) | 2.264 (n=36) | 1.864 (n=36) | 36 / 0 / 0 | 1.551x |
| fen_parse | 170.483 | 188.565 | 229.140 (n=36) | 241.760 (n=36) | 206.642 (n=36) | 285.301 (n=36) | 218.283 (n=36) | 36 / 0 / 0 | 1.177x |
| fen_write_native_ep | 69.350 | 106.269 | 289.754 (n=36) | 661.759 (n=36) | 128.686 (n=36) | 2029.108 (n=36) | 156.224 (n=36) | 36 / 0 / 0 | 1.852x |
| make_unmake_full | 14.846 | 22.873 | N/A | N/A | 18.712 (n=36) | N/A | N/A | 34 / 0 / 2 | 1.260x |
| materialize | 2.242 | 2.607 | 4.813 (n=36) | 3.641 (n=36) | 3.425 (n=36) | 5.626 (n=36) | 3.898 (n=36) | 36 / 0 / 0 | 1.442x |
| perft_bulk_d4 | 1.232 | 1.748 | 4.915 (n=36) | 2.043 (n=36) | 1.649 (n=36) | 2.810 (n=36) | 2.477 (n=36) | 32 / 0 / 4 | 1.330x |
| perft_full_d3 | 9.011 | 22.979 | 14.707 (n=36) | 16.435 (n=36) | 14.508 (n=36) | 20.262 (n=36) | 18.383 (n=36) | 36 / 0 / 0 | 1.534x |
| polyglot_key | 0.573 | 0.590 | 19.866 (n=12) | N/A | N/A | N/A | N/A | 12 / 0 / 0 | 34.646x |
| polyglot_recompute | 12.963 | 19.214 | 19.783 (n=12) | N/A | N/A | N/A | N/A | 12 / 0 / 0 | 1.526x |
| repetition_key | 0.983 | 1.326 | 20.266 (n=12) | N/A | N/A | N/A | N/A | 12 / 0 / 0 | 20.609x |
| replay_checked_native | 22.863 | 37.617 | 49.614 (n=12) | 24.673 (n=12) | 187.237 (n=12) | 176.435 (n=12) | 212.560 (n=12) | 10 / 0 / 2 | 1.079x |
| replay_trusted_native | 11.897 | 23.654 | 8.726 (n=12) | 18.339 (n=12) | 19.539 (n=12) | 25.033 (n=12) | 25.945 (n=12) | 4 / 0 / 8 | 0.733x |
| san_parse_all | 24.484 | 47.955 | 45.464 (n=36) | N/A | 106.628 (n=36) | N/A | N/A | 36 / 0 / 0 | 1.838x |
| san_render_native | 16.227 | 33.814 | 169.586 (n=36) | N/A | 41.239 (n=36) | N/A | N/A | 36 / 0 / 0 | 2.541x |
| snapshot | 1.297 | 2.162 | 2.232 (n=36) | 1.433 (n=36) | 4.010 (n=36) | 1.444 (n=36) | 1.414 (n=36) | 20 / 1 / 15 | 1.033x |
| startpos | 1.621 | 205.553 | 1.990 (n=6) | 123.757 (n=6) | 227.826 (n=6) | 305.399 (n=6) | 235.868 (n=6) | 5 / 0 / 1 | 1.228x |

## Strict non-wins and baseline regressions (>3%)

| Platform | Operation | Case | Winner | vs fastest peer | vs baseline | repeat spread |
|---|---|---|---|---:|---:|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.540x | 1.754x | 1.067x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.546x | 1.843x | 1.000x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.591x | 1.722x | 1.001x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.593x | 1.459x | 1.007x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.595x | 1.454x | 1.009x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.597x | 1.446x | 1.004x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.630x | 2.485x | 1.003x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | cozy | 0.881x | 1.215x | 1.004x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.882x | 2.630x | 1.194x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.901x | 1.184x | 1.004x |
| macos-15-native | snapshot | promotion | ferrum | 0.910x | 1.658x | 1.101x |
| ubuntu-24.04-arm-native | snapshot | promotion | cozy | 0.915x | 1.219x | 1.005x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.946x | 1.153x | 1.001x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.954x | 1.446x | 1.001x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.954x | 1.149x | 1.006x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.956x | 1.167x | 1.002x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.958x | 1.193x | 1.001x |
| macos-15-native | snapshot | tactical | ferrum | 0.961x | 1.339x | 1.004x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.965x | 1.188x | 1.001x |
| macos-15-native | snapshot | middlegame | ferrum | 0.967x | 1.205x | 1.402x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.974x | 1.523x | 1.007x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.977x | 1.387x | 1.006x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.989x | 1.358x | 1.005x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.992x | 1.299x | 1.006x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.994x | 2.216x | 1.005x |
| macos-15-native | snapshot | endgame | ferrum | 0.995x | 1.361x | 1.235x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.995x | 147.839x | 1.001x |
| ubuntu-24.04-pext | snapshot | tactical | chess | 0.998x | 2.109x | 1.001x |
| windows-2025-native | snapshot | promotion | ferrum | 0.999x | 1.618x | 1.008x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.999x | 2.237x | 1.007x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.999x | 1.080x | 1.006x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.999x | 1.119x | 1.039x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.999x | 2.110x | 1.000x |
| ubuntu-24.04-pext | snapshot | middlegame | tie | 1.000x | 2.108x | 1.001x |
| ubuntu-24.04-portable | corpus_materialize | seeded | giga | 1.053x | 0.948x | 1.004x |
| ubuntu-24.04-portable | materialize | promotion | giga | 1.072x | 0.831x | 1.003x |
| ubuntu-24.04-pext | corpus_count | lichess300 | giga | 1.141x | 0.966x | 1.002x |
| ubuntu-24.04-portable | materialize | middlegame | giga | 1.394x | 0.941x | 1.000x |
| macos-15-native | chess960_materialize | 960_start | giga | 1.562x | 0.902x | 1.248x |
| ubuntu-24.04-portable | materialize | kiwipete | giga | 1.703x | 0.917x | 1.002x |
| ubuntu-24.04-portable | materialize | tactical | giga | 1.805x | 0.969x | 1.007x |
| ubuntu-24.04-portable | repetition_key | seeded | giga | 18.551x | 0.950x | 1.001x |
| windows-2025-native | polyglot_key | lichess300 | giga | 19.704x | 0.914x | 1.155x |
| windows-2025-native | polyglot_key | seeded | giga | 34.519x | 0.949x | 1.016x |

## Cold first use (median ns; separate from strict matrix)

| Platform | Baseline | Giga | shakmaty | cozy | ultra | chess | ferrum |
|---|---:|---:|---:|---:|---:|---:|---:|
| macos-15-native | 123562125 | 5875 | 6375 | 8875 | 318857166 | 6459 | 6167 |
| ubuntu-24.04-arm-native | 153926497 | 6465 | 7872 | 11784 | 245008911 | 8544 | 9721 |
| ubuntu-24.04-native | 135788943 | 5283 | 7393 | 10739 | 220081147 | 9076 | 9151 |
| ubuntu-24.04-pext | 971286 | 5026 | 8924 | 9113 | 217032754 | 10074 | 8649 |
| ubuntu-24.04-portable | 129987046 | 6322 | 7282 | 11834 | 222606278 | 9049 | 9740 |
| windows-2025-native | 234432000 | 15100 | 22000 | 33300 | 390994700 | 26400 | 25200 |

## Board sizes (bytes; not heap allocation counts)

- macos-15-native: baseline `giga=144 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`; candidate `giga=96 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`.
- ubuntu-24.04-arm-native: baseline `giga=144 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`; candidate `giga=96 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`.
- ubuntu-24.04-native: baseline `giga=144 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`; candidate `giga=96 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`.
- ubuntu-24.04-pext: baseline `giga=144 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`; candidate `giga=96 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`.
- ubuntu-24.04-portable: baseline `giga=144 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`; candidate `giga=96 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`.
- windows-2025-native: baseline `giga=144 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`; candidate `giga=96 shakmaty=136 cozy=104 chess=104 ultra=248 ferrum=88`.

Matched-output and internal-only lanes are separately recorded in diagnostics.tsv; no diagnostic row contributes to the strict denominator. Snapshot batch raw results are also separate. Board sizes alone do not establish allocation or cache-miss behavior.
