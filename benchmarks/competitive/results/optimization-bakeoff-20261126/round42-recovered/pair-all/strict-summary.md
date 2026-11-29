| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 80 | 79 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 86 | 85 | 12 | 87 |
| ubuntu-24.04-pext | 84 | 83 | 12 | 87 |
| ubuntu-24.04-portable | 85 | 78 | 12 | 87 |
| windows-2025-native | 84 | 84 | 13 | 87 |
| ALL | 497 | 487 | 73 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.986x | 1.255x | 35/36 | 0.949x |
| chess960_materialize | 1.000x | 1.482x | 12/12 | 1.347x |
| chess960_perft_d3 | 0.990x | 1.506x | 12/12 | 1.328x |
| corpus_count | 1.157x | 1.329x | 12/12 | 1.041x |
| corpus_materialize | 1.036x | 1.180x | 12/12 | 1.054x |
| corpus_uci_sorted | 1.002x | 1.527x | 12/12 | 1.350x |
| count | 1.035x | 1.526x | 36/36 | 1.072x |
| fen_parse | 1.046x | 1.213x | 36/36 | 1.048x |
| fen_write_native_ep | 1.014x | 1.775x | 36/36 | 1.426x |
| make_unmake_full | 0.964x | 1.248x | 36/36 | 1.003x |
| materialize | 0.997x | 1.392x | 36/36 | 1.032x |
| perft_bulk_d4 | 1.051x | 1.309x | 34/36 | 0.918x |
| perft_full_d3 | 1.140x | 1.518x | 36/36 | 1.173x |
| polyglot_key | 0.972x | 33.389x | 12/12 | 16.540x |
| polyglot_recompute | 1.502x | 1.523x | 12/12 | 1.246x |
| repetition_key | 0.961x | 20.793x | 12/12 | 14.705x |
| replay_checked_native | 0.986x | 1.135x | 12/12 | 1.016x |
| replay_trusted_native | 0.954x | 0.732x | 4/12 | 0.530x |
| san_parse_all | 1.002x | 1.826x | 36/36 | 1.386x |
| san_render_native | 0.996x | 2.568x | 36/36 | 1.819x |
| snapshot | 0.967x | 1.097x | 24/36 | 0.886x |
| startpos | 0.979x | 1.167x | 4/6 | 0.986x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.530x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.546x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.585x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.593x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.595x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.608x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.619x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.812x |
| ubuntu-24.04-arm-native | snapshot | endgame | cozy | 0.886x |
| ubuntu-24.04-arm-native | snapshot | tactical | cozy | 0.917x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.918x |
| ubuntu-24.04-arm-native | snapshot | promotion | cozy | 0.934x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.937x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.953x |
| macos-15-native | snapshot | tactical | ferrum | 0.955x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.967x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.968x |
| macos-15-native | snapshot | endgame | ferrum | 0.975x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.980x |
| windows-2025-native | startpos | start | shakmaty | 0.986x |
| macos-15-native | snapshot | start | ferrum | 0.997x |
| macos-15-native | snapshot | promotion | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.998x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3125 | shakmaty | 5542 | 1.773x |
| ubuntu-24.04-arm-native | 6152 | shakmaty | 8632 | 1.403x |
| ubuntu-24.04-native | 8466 | shakmaty | 10900 | 1.288x |
| ubuntu-24.04-pext | 6635 | shakmaty | 7762 | 1.170x |
| ubuntu-24.04-portable | 5069 | shakmaty | 7035 | 1.388x |
| windows-2025-native | 16700 | shakmaty | 18200 | 1.090x |

Cold wins: 6/6 (separate from native cases).
