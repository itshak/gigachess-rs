| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 77 | 76 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 81 | 76 | 12 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 10 | 87 |
| ubuntu-24.04-portable | 80 | 79 | 15 | 87 |
| windows-2025-native | 86 | 84 | 12 | 87 |
| ALL | 487 | 477 | 73 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.972x | 1.233x | 35/36 | 0.941x |
| chess960_materialize | 0.992x | 1.467x | 12/12 | 1.286x |
| chess960_perft_d3 | 1.011x | 1.524x | 12/12 | 1.345x |
| corpus_count | 1.126x | 1.329x | 12/12 | 1.030x |
| corpus_materialize | 1.009x | 1.148x | 12/12 | 1.051x |
| corpus_uci_sorted | 0.999x | 1.494x | 12/12 | 1.372x |
| count | 1.039x | 1.543x | 36/36 | 1.087x |
| fen_parse | 1.027x | 1.224x | 36/36 | 1.015x |
| fen_write_native_ep | 1.006x | 1.782x | 36/36 | 1.419x |
| make_unmake_full | 0.955x | 1.246x | 36/36 | 1.009x |
| materialize | 0.999x | 1.373x | 33/36 | 0.953x |
| perft_bulk_d4 | 1.062x | 1.325x | 33/36 | 0.943x |
| perft_full_d3 | 1.181x | 1.590x | 36/36 | 1.283x |
| polyglot_key | 0.996x | 32.593x | 12/12 | 15.735x |
| polyglot_recompute | 1.473x | 1.483x | 12/12 | 1.139x |
| repetition_key | 0.985x | 20.295x | 12/12 | 13.934x |
| replay_checked_native | 0.994x | 1.149x | 12/12 | 1.040x |
| replay_trusted_native | 0.938x | 0.763x | 3/12 | 0.528x |
| san_parse_all | 0.992x | 1.810x | 36/36 | 1.316x |
| san_render_native | 1.005x | 2.515x | 36/36 | 1.855x |
| snapshot | 0.997x | 1.048x | 17/36 | 0.884x |
| startpos | 1.017x | 1.204x | 6/6 | 1.000x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.528x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.546x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.587x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.588x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.609x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.617x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | chess | 0.884x |
| ubuntu-24.04-arm-native | snapshot | promotion | cozy | 0.901x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.903x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.918x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.930x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.935x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.941x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.943x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.953x |
| macos-15-native | materialize | kiwipete | ultra | 0.953x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.956x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.965x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.966x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.970x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.976x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.980x |
| macos-15-native | materialize | tactical | ultra | 0.980x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.983x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.987x |
| macos-15-native | materialize | middlegame | ultra | 0.987x |
| macos-15-native | snapshot | tactical | ferrum | 0.995x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.995x |
| macos-15-native | snapshot | promotion | ferrum | 0.996x |
| macos-15-native | snapshot | start | ferrum | 0.996x |
| macos-15-native | snapshot | middlegame | ferrum | 0.997x |
| ubuntu-24.04-native | snapshot | start | chess | 0.997x |
| ubuntu-24.04-native | snapshot | kiwipete | chess | 0.999x |
| ubuntu-24.04-native | snapshot | promotion | chess | 1.000x |
| ubuntu-24.04-native | snapshot | tactical | chess | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3958 | shakmaty | 5417 | 1.369x |
| ubuntu-24.04-arm-native | 6728 | shakmaty | 9512 | 1.414x |
| ubuntu-24.04-native | 5335 | shakmaty | 6797 | 1.274x |
| ubuntu-24.04-pext | 6824 | shakmaty | 8824 | 1.293x |
| ubuntu-24.04-portable | 6774 | shakmaty | 7557 | 1.116x |
| windows-2025-native | 17900 | shakmaty | 23600 | 1.318x |

Cold wins: 6/6 (separate from native cases).
