| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 76 | 73 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 83 | 83 | 13 | 87 |
| ubuntu-24.04-pext | 86 | 86 | 13 | 87 |
| ubuntu-24.04-portable | 80 | 78 | 13 | 87 |
| windows-2025-native | 87 | 85 | 12 | 87 |
| ALL | 490 | 483 | 75 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.957x | 1.225x | 33/36 | 0.828x |
| chess960_materialize | 0.991x | 1.453x | 12/12 | 1.212x |
| chess960_perft_d3 | 0.974x | 1.513x | 12/12 | 1.293x |
| corpus_count | 1.104x | 1.405x | 12/12 | 1.007x |
| corpus_materialize | 1.004x | 1.198x | 12/12 | 1.090x |
| corpus_uci_sorted | 1.007x | 1.555x | 12/12 | 1.341x |
| count | 1.048x | 1.526x | 36/36 | 1.163x |
| fen_parse | 0.972x | 1.182x | 33/36 | 0.975x |
| fen_write_native_ep | 0.987x | 1.648x | 36/36 | 1.419x |
| make_unmake_full | 0.963x | 1.315x | 36/36 | 1.064x |
| materialize | 1.011x | 1.248x | 35/36 | 0.954x |
| perft_bulk_d4 | 1.035x | 1.390x | 36/36 | 1.039x |
| perft_full_d3 | 1.188x | 1.550x | 36/36 | 1.312x |
| polyglot_key | 0.980x | 25.849x | 12/12 | 15.954x |
| polyglot_recompute | 1.307x | 1.334x | 12/12 | 1.128x |
| repetition_key | 1.023x | 19.639x | 12/12 | 14.537x |
| replay_checked_native | 0.978x | 1.123x | 12/12 | 1.047x |
| replay_trusted_native | 0.958x | 0.816x | 5/12 | 0.509x |
| san_parse_all | 0.996x | 1.971x | 36/36 | 1.329x |
| san_render_native | 1.010x | 2.609x | 36/36 | 1.819x |
| snapshot | 0.999x | 1.100x | 18/36 | 0.936x |
| startpos | 1.001x | 1.238x | 6/6 | 1.001x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.509x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.573x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.666x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.686x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.694x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.710x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.828x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.850x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.936x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | cozy | 0.949x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.950x |
| macos-15-native | snapshot | middlegame | ferrum | 0.952x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.953x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.954x |
| macos-15-native | materialize | kiwipete | ultra | 0.954x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.955x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.956x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.962x |
| macos-15-native | apply_children_full | middlegame | shakmaty | 0.968x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.972x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.974x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.975x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.976x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.977x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.978x |
| macos-15-native | snapshot | endgame | ferrum | 0.984x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.984x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.993x |
| macos-15-native | snapshot | tactical | ferrum | 0.995x |
| macos-15-native | snapshot | start | ferrum | 0.997x |
| macos-15-native | snapshot | promotion | ferrum | 0.998x |
| ubuntu-24.04-native | fen_parse | promotion | ultra | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2834 | ferrum | 8667 | 3.058x |
| ubuntu-24.04-arm-native | 6759 | shakmaty | 8839 | 1.308x |
| ubuntu-24.04-native | 8917 | shakmaty | 10731 | 1.203x |
| ubuntu-24.04-pext | 7103 | shakmaty | 10008 | 1.409x |
| ubuntu-24.04-portable | 7532 | shakmaty | 9785 | 1.299x |
| windows-2025-native | 11100 | shakmaty | 17200 | 1.550x |

Cold wins: 6/6 (separate from native cases).
