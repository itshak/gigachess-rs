| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 86 | 85 | 13 | 87 |
| ubuntu-24.04-pext | 81 | 77 | 12 | 87 |
| ubuntu-24.04-portable | 81 | 78 | 14 | 87 |
| windows-2025-native | 85 | 84 | 12 | 87 |
| ALL | 491 | 480 | 75 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.986x | 1.232x | 35/36 | 0.986x |
| chess960_materialize | 1.010x | 1.463x | 12/12 | 1.287x |
| chess960_perft_d3 | 1.015x | 1.529x | 12/12 | 1.344x |
| corpus_count | 1.080x | 1.385x | 12/12 | 1.084x |
| corpus_materialize | 0.958x | 1.214x | 12/12 | 1.075x |
| corpus_uci_sorted | 0.976x | 1.527x | 12/12 | 1.092x |
| count | 1.001x | 1.531x | 36/36 | 1.124x |
| fen_parse | 0.979x | 1.208x | 36/36 | 1.011x |
| fen_write_native_ep | 0.984x | 1.678x | 36/36 | 1.428x |
| make_unmake_full | 0.994x | 1.305x | 36/36 | 1.013x |
| materialize | 0.972x | 1.297x | 35/36 | 0.989x |
| perft_bulk_d4 | 1.032x | 1.384x | 35/36 | 0.975x |
| perft_full_d3 | 1.161x | 1.567x | 36/36 | 1.287x |
| polyglot_key | 1.017x | 27.726x | 12/12 | 16.226x |
| polyglot_recompute | 1.415x | 1.405x | 12/12 | 1.144x |
| repetition_key | 1.013x | 20.116x | 12/12 | 14.436x |
| replay_checked_native | 0.964x | 1.130x | 11/12 | 0.992x |
| replay_trusted_native | 1.008x | 0.869x | 5/12 | 0.519x |
| san_parse_all | 1.005x | 1.933x | 36/36 | 1.522x |
| san_render_native | 1.001x | 2.523x | 36/36 | 1.592x |
| snapshot | 0.979x | 1.026x | 16/36 | 0.523x |
| startpos | 0.983x | 1.211x | 6/6 | 1.008x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.519x |
| macos-15-native | snapshot | kiwipete | chess | 0.523x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.588x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.660x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.701x |
| macos-15-native | snapshot | middlegame | ferrum | 0.750x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.781x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.857x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.950x |
| macos-15-native | snapshot | tactical | ferrum | 0.970x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.975x |
| ubuntu-24.04-pext | snapshot | tactical | cozy | 0.983x |
| macos-15-native | apply_children_full | tactical | chess | 0.986x |
| ubuntu-24.04-pext | snapshot | endgame | cozy | 0.986x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.987x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.989x |
| windows-2025-native | snapshot | start | ferrum | 0.989x |
| macos-15-native | materialize | middlegame | ultra | 0.989x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.991x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.992x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.992x |
| ubuntu-24.04-pext | snapshot | promotion | chess | 0.992x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.993x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.995x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.998x |
| macos-15-native | snapshot | endgame | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4292 | chess | 9250 | 2.155x |
| ubuntu-24.04-arm-native | 5919 | shakmaty | 7680 | 1.298x |
| ubuntu-24.04-native | 9158 | shakmaty | 12173 | 1.329x |
| ubuntu-24.04-pext | 5674 | shakmaty | 7888 | 1.390x |
| ubuntu-24.04-portable | 6099 | shakmaty | 8032 | 1.317x |
| windows-2025-native | 13700 | shakmaty | 17600 | 1.285x |

Cold wins: 6/6 (separate from native cases).
