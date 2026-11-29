| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 80 | 75 | 12 | 87 |
| ubuntu-24.04-arm-native | 80 | 78 | 12 | 87 |
| ubuntu-24.04-native | 81 | 79 | 13 | 87 |
| ubuntu-24.04-pext | 85 | 85 | 13 | 87 |
| ubuntu-24.04-portable | 82 | 79 | 13 | 87 |
| windows-2025-native | 80 | 79 | 12 | 87 |
| ALL | 488 | 475 | 75 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.973x | 1.267x | 35/36 | 0.976x |
| chess960_materialize | 0.980x | 1.451x | 12/12 | 1.198x |
| chess960_perft_d3 | 1.012x | 1.517x | 12/12 | 1.351x |
| corpus_count | 1.194x | 1.315x | 12/12 | 1.007x |
| corpus_materialize | 1.003x | 1.135x | 12/12 | 1.033x |
| corpus_uci_sorted | 1.010x | 1.509x | 12/12 | 1.377x |
| count | 1.024x | 1.524x | 36/36 | 1.054x |
| fen_parse | 0.982x | 1.186x | 36/36 | 1.039x |
| fen_write_native_ep | 1.005x | 1.782x | 36/36 | 1.420x |
| make_unmake_full | 0.972x | 1.265x | 36/36 | 1.034x |
| materialize | 1.007x | 1.385x | 33/36 | 0.911x |
| perft_bulk_d4 | 1.055x | 1.316x | 34/36 | 0.915x |
| perft_full_d3 | 1.128x | 1.499x | 36/36 | 1.041x |
| polyglot_key | 0.992x | 33.002x | 12/12 | 16.145x |
| polyglot_recompute | 1.508x | 1.495x | 12/12 | 1.155x |
| repetition_key | 0.926x | 19.852x | 12/12 | 14.475x |
| replay_checked_native | 0.964x | 1.123x | 12/12 | 1.012x |
| replay_trusted_native | 0.989x | 0.793x | 5/12 | 0.523x |
| san_parse_all | 1.016x | 1.856x | 36/36 | 1.500x |
| san_render_native | 0.991x | 2.472x | 36/36 | 1.552x |
| snapshot | 0.810x | 0.978x | 15/36 | 0.820x |
| startpos | 0.920x | 1.176x | 6/6 | 1.082x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.523x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.548x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.593x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.611x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.613x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.621x |
| windows-2025-native | snapshot | endgame | ferrum | 0.820x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.828x |
| windows-2025-native | snapshot | tactical | ferrum | 0.838x |
| windows-2025-native | snapshot | start | ferrum | 0.843x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.843x |
| windows-2025-native | snapshot | promotion | ferrum | 0.844x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.869x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.892x |
| macos-15-native | materialize | middlegame | ultra | 0.911x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.915x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.933x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.933x |
| ubuntu-24.04-arm-native | snapshot | tactical | chess | 0.941x |
| ubuntu-24.04-arm-native | snapshot | promotion | cozy | 0.956x |
| macos-15-native | snapshot | endgame | ferrum | 0.974x |
| macos-15-native | snapshot | middlegame | ferrum | 0.974x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.976x |
| macos-15-native | snapshot | tactical | ferrum | 0.978x |
| windows-2025-native | materialize | kiwipete | ultra | 0.985x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.985x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.988x |
| ubuntu-24.04-native | snapshot | start | ferrum | 0.992x |
| macos-15-native | materialize | kiwipete | ultra | 0.996x |
| ubuntu-24.04-native | snapshot | tactical | cozy | 0.997x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.997x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.999x |
| ubuntu-24.04-native | snapshot | endgame | cozy | 1.000x |
| ubuntu-24.04-native | snapshot | kiwipete | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3500 | shakmaty | 5583 | 1.595x |
| ubuntu-24.04-arm-native | 6432 | ferrum | 9225 | 1.434x |
| ubuntu-24.04-native | 6390 | shakmaty | 8091 | 1.266x |
| ubuntu-24.04-pext | 5868 | shakmaty | 7461 | 1.271x |
| ubuntu-24.04-portable | 6915 | shakmaty | 8712 | 1.260x |
| windows-2025-native | 16900 | shakmaty | 23700 | 1.402x |

Cold wins: 6/6 (separate from native cases).
