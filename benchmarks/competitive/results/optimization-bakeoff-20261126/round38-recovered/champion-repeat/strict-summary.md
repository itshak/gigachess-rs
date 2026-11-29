| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 11 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 81 | 79 | 15 | 87 |
| ubuntu-24.04-pext | 82 | 77 | 12 | 87 |
| ubuntu-24.04-portable | 80 | 78 | 12 | 87 |
| windows-2025-native | 87 | 84 | 12 | 87 |
| ALL | 487 | 473 | 74 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.999x | 1.249x | 35/36 | 0.936x |
| chess960_materialize | 0.993x | 1.479x | 12/12 | 1.279x |
| chess960_perft_d3 | 1.017x | 1.516x | 12/12 | 1.327x |
| corpus_count | 1.136x | 1.354x | 12/12 | 1.071x |
| corpus_materialize | 0.990x | 1.165x | 12/12 | 1.050x |
| corpus_uci_sorted | 0.996x | 1.533x | 12/12 | 1.443x |
| count | 1.035x | 1.537x | 36/36 | 1.080x |
| fen_parse | 0.993x | 1.167x | 33/36 | 0.915x |
| fen_write_native_ep | 1.012x | 1.794x | 36/36 | 1.373x |
| make_unmake_full | 0.958x | 1.239x | 34/36 | 0.948x |
| materialize | 0.988x | 1.297x | 34/36 | 0.986x |
| perft_bulk_d4 | 1.054x | 1.353x | 34/36 | 0.970x |
| perft_full_d3 | 1.187x | 1.554x | 36/36 | 1.293x |
| polyglot_key | 1.036x | 29.151x | 12/12 | 16.267x |
| polyglot_recompute | 1.440x | 1.432x | 12/12 | 1.144x |
| repetition_key | 1.023x | 20.766x | 12/12 | 14.266x |
| replay_checked_native | 0.987x | 1.133x | 12/12 | 1.024x |
| replay_trusted_native | 0.970x | 0.827x | 5/12 | 0.469x |
| san_parse_all | 1.005x | 1.881x | 36/36 | 1.386x |
| san_render_native | 1.015x | 2.490x | 36/36 | 1.664x |
| snapshot | 1.011x | 1.063x | 18/36 | 0.935x |
| startpos | 0.995x | 1.203x | 6/6 | 1.002x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.469x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.548x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.589x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.624x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.628x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.896x |
| ubuntu-24.04-native | fen_parse | tactical | ultra | 0.915x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.935x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.936x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.936x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.940x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.946x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.948x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.962x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.968x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.970x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.975x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.976x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.978x |
| macos-15-native | snapshot | tactical | ferrum | 0.981x |
| macos-15-native | snapshot | endgame | ferrum | 0.982x |
| macos-15-native | snapshot | start | ferrum | 0.982x |
| macos-15-native | materialize | middlegame | ultra | 0.986x |
| ubuntu-24.04-native | fen_parse | promotion | ultra | 0.989x |
| ubuntu-24.04-pext | snapshot | start | chess | 0.990x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.990x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.991x |
| macos-15-native | snapshot | promotion | ferrum | 0.994x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.995x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.996x |
| ubuntu-24.04-pext | snapshot | tactical | cozy | 0.996x |
| ubuntu-24.04-pext | snapshot | middlegame | cozy | 0.997x |
| ubuntu-24.04-native | materialize | kiwipete | ultra | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 7333 | chess | 7667 | 1.046x |
| ubuntu-24.04-arm-native | 6560 | shakmaty | 9103 | 1.388x |
| ubuntu-24.04-native | 6140 | shakmaty | 9374 | 1.527x |
| ubuntu-24.04-pext | 6427 | shakmaty | 7665 | 1.193x |
| ubuntu-24.04-portable | 7435 | shakmaty | 8260 | 1.111x |
| windows-2025-native | 12600 | shakmaty | 17700 | 1.405x |

Cold wins: 6/6 (separate from native cases).
