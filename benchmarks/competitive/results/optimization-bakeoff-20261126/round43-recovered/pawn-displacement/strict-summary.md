| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 81 | 80 | 16 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 85 | 84 | 17 | 87 |
| ubuntu-24.04-pext | 87 | 87 | 16 | 87 |
| ubuntu-24.04-portable | 84 | 79 | 12 | 87 |
| windows-2025-native | 83 | 82 | 12 | 87 |
| ALL | 498 | 490 | 85 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.958x | 1.224x | 34/36 | 0.961x |
| chess960_materialize | 1.023x | 1.506x | 12/12 | 1.291x |
| chess960_perft_d3 | 0.999x | 1.517x | 12/12 | 1.345x |
| corpus_count | 1.129x | 1.352x | 11/12 | 0.954x |
| corpus_materialize | 1.011x | 1.181x | 12/12 | 1.038x |
| corpus_uci_sorted | 1.012x | 1.491x | 12/12 | 1.217x |
| count | 1.036x | 1.530x | 36/36 | 1.072x |
| fen_parse | 1.069x | 1.215x | 35/36 | 0.948x |
| fen_write_native_ep | 0.994x | 1.754x | 36/36 | 1.232x |
| make_unmake_full | 0.934x | 1.223x | 35/36 | 0.936x |
| materialize | 1.019x | 1.340x | 34/36 | 0.926x |
| perft_bulk_d4 | 1.050x | 1.333x | 35/36 | 0.957x |
| perft_full_d3 | 1.197x | 1.531x | 36/36 | 1.266x |
| polyglot_key | 1.008x | 31.939x | 12/12 | 16.396x |
| polyglot_recompute | 1.502x | 1.477x | 12/12 | 1.193x |
| repetition_key | 1.067x | 21.335x | 12/12 | 14.315x |
| replay_checked_native | 0.974x | 1.130x | 12/12 | 1.034x |
| replay_trusted_native | 0.947x | 0.757x | 5/12 | 0.419x |
| san_parse_all | 0.991x | 1.919x | 36/36 | 1.405x |
| san_render_native | 0.990x | 2.569x | 36/36 | 1.675x |
| snapshot | 1.112x | 1.139x | 28/36 | 0.926x |
| startpos | 1.080x | 1.208x | 5/6 | 1.000x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.419x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.504x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.547x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.620x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.624x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.668x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.833x |
| macos-15-native | materialize | kiwipete | ultra | 0.926x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.926x |
| windows-2025-native | make_unmake_full | promotion | ultra | 0.936x |
| macos-15-native | fen_parse | endgame | shakmaty | 0.948x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.954x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.957x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.958x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.961x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.961x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.965x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.965x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.965x |
| macos-15-native | materialize | tactical | ultra | 0.981x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.992x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.993x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.994x |
| windows-2025-native | startpos | start | shakmaty | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2708 | shakmaty | 5416 | 2.000x |
| ubuntu-24.04-arm-native | 6560 | shakmaty | 8056 | 1.228x |
| ubuntu-24.04-native | 5921 | shakmaty | 7831 | 1.323x |
| ubuntu-24.04-pext | 6539 | shakmaty | 8583 | 1.313x |
| ubuntu-24.04-portable | 8286 | shakmaty | 7130 | 0.860x |
| windows-2025-native | 14100 | shakmaty | 14600 | 1.035x |

Cold wins: 5/6 (separate from native cases).
