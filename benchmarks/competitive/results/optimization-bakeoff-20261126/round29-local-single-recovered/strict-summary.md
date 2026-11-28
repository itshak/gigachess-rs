| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 75 | 13 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 85 | 12 | 87 |
| ubuntu-24.04-pext | 85 | 85 | 15 | 87 |
| ubuntu-24.04-portable | 81 | 81 | 13 | 87 |
| windows-2025-native | 84 | 83 | 12 | 87 |
| ALL | 492 | 488 | 77 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.001x | 1.281x | 35/36 | 0.990x |
| chess960_materialize | 1.022x | 1.510x | 12/12 | 1.263x |
| chess960_perft_d3 | 1.025x | 1.532x | 12/12 | 1.360x |
| corpus_count | 1.140x | 1.336x | 11/12 | 0.912x |
| corpus_materialize | 1.005x | 1.139x | 12/12 | 1.012x |
| corpus_uci_sorted | 0.996x | 1.494x | 12/12 | 1.325x |
| count | 1.036x | 1.517x | 36/36 | 1.003x |
| fen_parse | 1.054x | 1.229x | 36/36 | 1.033x |
| fen_write_native_ep | 1.017x | 1.758x | 36/36 | 1.417x |
| make_unmake_full | 1.029x | 1.335x | 36/36 | 1.045x |
| materialize | 1.043x | 1.370x | 36/36 | 1.017x |
| perft_bulk_d4 | 1.049x | 1.312x | 32/36 | 0.869x |
| perft_full_d3 | 1.228x | 1.621x | 36/36 | 1.291x |
| polyglot_key | 1.028x | 32.334x | 12/12 | 15.849x |
| polyglot_recompute | 1.497x | 1.495x | 12/12 | 1.143x |
| repetition_key | 1.050x | 21.297x | 12/12 | 13.833x |
| replay_checked_native | 1.006x | 1.164x | 12/12 | 1.103x |
| replay_trusted_native | 1.018x | 0.823x | 5/12 | 0.524x |
| san_parse_all | 1.002x | 1.908x | 36/36 | 1.458x |
| san_render_native | 1.004x | 2.617x | 36/36 | 1.699x |
| snapshot | 0.987x | 1.077x | 20/36 | 0.673x |
| startpos | 1.073x | 1.191x | 5/6 | 0.991x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.524x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.547x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.596x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.671x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.673x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.707x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.717x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.857x |
| macos-15-native | perft_bulk_d4 | kiwipete | ultra | 0.869x |
| macos-15-native | snapshot | promotion | ferrum | 0.881x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.907x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.912x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.943x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.947x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.949x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.951x |
| macos-15-native | snapshot | middlegame | ferrum | 0.954x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.967x |
| macos-15-native | snapshot | start | ferrum | 0.973x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.984x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.989x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.989x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.989x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.990x |
| macos-15-native | apply_children_full | kiwipete | cozy | 0.990x |
| windows-2025-native | startpos | start | shakmaty | 0.991x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.993x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5416 | ferrum | 7000 | 1.292x |
| ubuntu-24.04-arm-native | 6792 | shakmaty | 9215 | 1.357x |
| ubuntu-24.04-native | 5943 | shakmaty | 7952 | 1.338x |
| ubuntu-24.04-pext | 5846 | shakmaty | 7520 | 1.286x |
| ubuntu-24.04-portable | 6189 | shakmaty | 8572 | 1.385x |
| windows-2025-native | 15900 | shakmaty | 20500 | 1.289x |

Cold wins: 6/6 (separate from native cases).
