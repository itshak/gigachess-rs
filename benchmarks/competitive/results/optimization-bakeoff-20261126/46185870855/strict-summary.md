| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 74 | 73 | 14 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 84 | 74 | 11 | 87 |
| ubuntu-24.04-pext | 79 | 79 | 9 | 87 |
| ubuntu-24.04-portable | 87 | 86 | 13 | 87 |
| windows-2025-native | 87 | 85 | 12 | 87 |
| ALL | 490 | 476 | 71 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.979x | 1.257x | 34/36 | 0.956x |
| chess960_materialize | 1.003x | 1.473x | 12/12 | 1.310x |
| chess960_perft_d3 | 1.013x | 1.545x | 12/12 | 1.353x |
| corpus_count | 1.118x | 1.283x | 11/12 | 0.959x |
| corpus_materialize | 1.009x | 1.169x | 12/12 | 1.002x |
| corpus_uci_sorted | 1.012x | 1.515x | 12/12 | 1.422x |
| count | 1.032x | 1.524x | 36/36 | 1.043x |
| fen_parse | 0.992x | 1.216x | 36/36 | 1.022x |
| fen_write_native_ep | 0.997x | 1.724x | 36/36 | 1.420x |
| make_unmake_full | 0.976x | 1.290x | 36/36 | 1.025x |
| materialize | 1.021x | 1.350x | 36/36 | 1.038x |
| perft_bulk_d4 | 1.060x | 1.323x | 33/36 | 0.919x |
| perft_full_d3 | 1.196x | 1.561x | 36/36 | 1.270x |
| polyglot_key | 1.006x | 29.703x | 12/12 | 15.428x |
| polyglot_recompute | 1.427x | 1.433x | 12/12 | 1.137x |
| repetition_key | 1.040x | 20.909x | 12/12 | 13.789x |
| replay_checked_native | 0.939x | 1.101x | 10/12 | 0.871x |
| replay_trusted_native | 1.017x | 0.871x | 6/12 | 0.592x |
| san_parse_all | 1.023x | 1.888x | 36/36 | 1.357x |
| san_render_native | 0.987x | 2.480x | 36/36 | 1.562x |
| snapshot | 0.996x | 1.027x | 19/36 | 0.922x |
| startpos | 0.976x | 1.280x | 5/6 | 0.999x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.592x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.600x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.680x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.696x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.704x |
| macos-15-native | replay_checked_native | seeded | cozy | 0.871x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.919x |
| macos-15-native | snapshot | start | cozy | 0.922x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.923x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.936x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.947x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.949x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.950x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.950x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.951x |
| macos-15-native | apply_children_full | kiwipete | shakmaty | 0.956x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.959x |
| macos-15-native | snapshot | tactical | ferrum | 0.963x |
| macos-15-native | snapshot | promotion | ferrum | 0.968x |
| macos-15-native | snapshot | middlegame | ferrum | 0.974x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.985x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.988x |
| macos-15-native | replay_checked_native | lichess300 | cozy | 0.989x |
| ubuntu-24.04-pext | snapshot | tactical | chess | 0.990x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.992x |
| ubuntu-24.04-pext | snapshot | endgame | cozy | 0.992x |
| ubuntu-24.04-pext | snapshot | start | chess | 0.994x |
| ubuntu-24.04-pext | snapshot | promotion | cozy | 0.997x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5917 | shakmaty | 10250 | 1.732x |
| ubuntu-24.04-arm-native | 5720 | shakmaty | 7808 | 1.365x |
| ubuntu-24.04-native | 8299 | chess | 9832 | 1.185x |
| ubuntu-24.04-pext | 5280 | shakmaty | 6184 | 1.171x |
| ubuntu-24.04-portable | 6820 | shakmaty | 10165 | 1.490x |
| windows-2025-native | 13300 | shakmaty | 16600 | 1.248x |

Cold wins: 6/6 (separate from native cases).
