| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 71 | 70 | 17 | 87 |
| ubuntu-24.04-arm-native | 78 | 77 | 12 | 87 |
| ubuntu-24.04-native | 79 | 77 | 13 | 87 |
| ubuntu-24.04-pext | 83 | 76 | 11 | 87 |
| ubuntu-24.04-portable | 83 | 79 | 13 | 87 |
| windows-2025-native | 77 | 76 | 12 | 87 |
| ALL | 471 | 455 | 78 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.958x | 1.215x | 36/36 | 1.016x |
| chess960_materialize | 0.927x | 1.394x | 12/12 | 1.226x |
| chess960_perft_d3 | 0.935x | 1.402x | 12/12 | 1.288x |
| corpus_count | 1.124x | 1.285x | 12/12 | 1.078x |
| corpus_materialize | 0.969x | 1.161x | 12/12 | 1.039x |
| corpus_uci_sorted | 0.979x | 1.522x | 12/12 | 1.327x |
| count | 0.991x | 1.462x | 36/36 | 1.037x |
| fen_parse | 1.038x | 1.185x | 34/36 | 0.789x |
| fen_write_native_ep | 1.002x | 1.713x | 36/36 | 1.357x |
| make_unmake_full | 0.959x | 1.212x | 32/36 | 0.740x |
| materialize | 0.970x | 1.316x | 32/36 | 0.794x |
| perft_bulk_d4 | 1.012x | 1.243x | 33/36 | 0.885x |
| perft_full_d3 | 1.043x | 1.391x | 35/36 | 0.868x |
| polyglot_key | 1.020x | 34.381x | 12/12 | 16.746x |
| polyglot_recompute | 1.438x | 1.495x | 12/12 | 1.102x |
| repetition_key | 1.003x | 21.570x | 12/12 | 13.687x |
| replay_checked_native | 0.952x | 1.116x | 11/12 | 0.966x |
| replay_trusted_native | 0.977x | 0.787x | 3/12 | 0.475x |
| san_parse_all | 1.018x | 1.878x | 36/36 | 1.484x |
| san_render_native | 1.030x | 2.668x | 36/36 | 1.796x |
| snapshot | 0.670x | 0.944x | 10/36 | 0.589x |
| startpos | 1.147x | 1.840x | 5/6 | 0.750x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.475x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.585x |
| macos-15-native | snapshot | promotion | ferrum | 0.589x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.626x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.652x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.677x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.730x |
| macos-15-native | make_unmake_full | tactical | ultra | 0.740x |
| ubuntu-24.04-arm-native | startpos | start | shakmaty | 0.750x |
| macos-15-native | fen_parse | promotion | cozy | 0.789x |
| macos-15-native | materialize | tactical | ultra | 0.794x |
| macos-15-native | materialize | start | ferrum | 0.804x |
| macos-15-native | snapshot | middlegame | ferrum | 0.822x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.838x |
| macos-15-native | perft_full_d3 | promotion | ultra | 0.868x |
| macos-15-native | snapshot | kiwipete | chess | 0.876x |
| ubuntu-24.04-arm-native | snapshot | endgame | chess | 0.880x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.885x |
| ubuntu-24.04-arm-native | snapshot | tactical | chess | 0.885x |
| ubuntu-24.04-arm-native | snapshot | promotion | chess | 0.893x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.897x |
| macos-15-native | materialize | kiwipete | ultra | 0.901x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.903x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.910x |
| macos-15-native | snapshot | endgame | ferrum | 0.911x |
| windows-2025-native | snapshot | middlegame | ultra | 0.913x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | chess | 0.915x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.919x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.922x |
| windows-2025-native | snapshot | promotion | ultra | 0.928x |
| windows-2025-native | snapshot | tactical | ultra | 0.928x |
| windows-2025-native | snapshot | start | ultra | 0.928x |
| macos-15-native | snapshot | start | ferrum | 0.932x |
| windows-2025-native | snapshot | kiwipete | ultra | 0.932x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.938x |
| windows-2025-native | snapshot | endgame | ultra | 0.954x |
| macos-15-native | materialize | endgame | ultra | 0.962x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.966x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.969x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.970x |
| windows-2025-native | make_unmake_full | tactical | ultra | 0.980x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.980x |
| macos-15-native | fen_parse | kiwipete | shakmaty | 0.985x |
| ubuntu-24.04-native | snapshot | start | ferrum | 0.998x |
| ubuntu-24.04-pext | snapshot | tactical | ferrum | 0.998x |
| ubuntu-24.04-native | snapshot | kiwipete | cozy | 0.999x |
| ubuntu-24.04-native | snapshot | promotion | cozy | 0.999x |
| ubuntu-24.04-native | snapshot | tactical | chess | 0.999x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 1.000x |
| macos-15-native | snapshot | tactical | ferrum | 1.000x |
| ubuntu-24.04-native | snapshot | middlegame | cozy | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 10417 | shakmaty | 13709 | 1.316x |
| ubuntu-24.04-arm-native | 6088 | chess | 8873 | 1.457x |
| ubuntu-24.04-native | 5137 | chess | 7888 | 1.536x |
| ubuntu-24.04-pext | 5701 | shakmaty | 7489 | 1.314x |
| ubuntu-24.04-portable | 6149 | shakmaty | 8052 | 1.309x |
| windows-2025-native | 15400 | shakmaty | 23800 | 1.545x |

Cold wins: 6/6 (separate from native cases).
