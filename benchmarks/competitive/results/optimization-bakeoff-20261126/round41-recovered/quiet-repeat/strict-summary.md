| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 85 | 79 | 16 | 87 |
| ubuntu-24.04-pext | 84 | 83 | 13 | 87 |
| ubuntu-24.04-portable | 80 | 78 | 13 | 87 |
| windows-2025-native | 81 | 77 | 13 | 87 |
| ALL | 487 | 472 | 79 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.999x | 1.258x | 35/36 | 0.946x |
| chess960_materialize | 0.947x | 1.446x | 12/12 | 1.149x |
| chess960_perft_d3 | 0.971x | 1.511x | 12/12 | 1.292x |
| corpus_count | 1.095x | 1.356x | 12/12 | 1.063x |
| corpus_materialize | 1.041x | 1.162x | 12/12 | 1.047x |
| corpus_uci_sorted | 0.995x | 1.480x | 12/12 | 1.264x |
| count | 1.022x | 1.513x | 35/36 | 0.952x |
| fen_parse | 1.014x | 1.136x | 34/36 | 0.945x |
| fen_write_native_ep | 1.029x | 1.782x | 36/36 | 1.450x |
| make_unmake_full | 0.954x | 1.251x | 36/36 | 1.024x |
| materialize | 0.983x | 1.322x | 34/36 | 0.890x |
| perft_bulk_d4 | 1.065x | 1.353x | 34/36 | 0.973x |
| perft_full_d3 | 1.167x | 1.513x | 36/36 | 1.067x |
| polyglot_key | 1.005x | 30.551x | 12/12 | 16.474x |
| polyglot_recompute | 1.427x | 1.452x | 12/12 | 1.179x |
| repetition_key | 1.010x | 20.406x | 12/12 | 14.621x |
| replay_checked_native | 0.982x | 1.101x | 10/12 | 0.988x |
| replay_trusted_native | 0.949x | 0.764x | 3/12 | 0.544x |
| san_parse_all | 0.953x | 1.858x | 36/36 | 1.396x |
| san_render_native | 0.984x | 2.530x | 36/36 | 1.621x |
| snapshot | 1.020x | 1.073x | 21/36 | 0.804x |
| startpos | 1.002x | 1.196x | 5/6 | 1.000x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.544x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.549x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.587x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.587x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.611x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.654x |
| macos-15-native | snapshot | endgame | ferrum | 0.804x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.846x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.875x |
| windows-2025-native | snapshot | promotion | ferrum | 0.889x |
| macos-15-native | materialize | tactical | ultra | 0.890x |
| macos-15-native | materialize | kiwipete | ultra | 0.893x |
| macos-15-native | snapshot | kiwipete | chess | 0.917x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.935x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.936x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.937x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.940x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.942x |
| macos-15-native | fen_parse | tactical | shakmaty | 0.945x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.946x |
| windows-2025-native | count | middlegame | cozy | 0.952x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.973x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.983x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.988x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.990x |
| macos-15-native | snapshot | middlegame | ferrum | 0.992x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.993x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.994x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.996x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.996x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 1.000x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 1.000x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 1.000x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6375 | shakmaty | 9792 | 1.536x |
| ubuntu-24.04-arm-native | 7208 | shakmaty | 9080 | 1.260x |
| ubuntu-24.04-native | 6620 | shakmaty | 8572 | 1.295x |
| ubuntu-24.04-pext | 5077 | shakmaty | 7124 | 1.403x |
| ubuntu-24.04-portable | 5374 | shakmaty | 6587 | 1.226x |
| windows-2025-native | 17100 | shakmaty | 23100 | 1.351x |

Cold wins: 6/6 (separate from native cases).
