| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 75 | 74 | 12 | 87 |
| ubuntu-24.04-arm-native | 76 | 76 | 12 | 87 |
| ubuntu-24.04-native | 79 | 74 | 12 | 87 |
| ubuntu-24.04-pext | 78 | 78 | 11 | 87 |
| ubuntu-24.04-portable | 83 | 83 | 12 | 87 |
| windows-2025-native | 81 | 76 | 12 | 87 |
| ALL | 472 | 461 | 71 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.945x | 1.259x | 32/36 | 0.948x |
| chess960_materialize | 0.942x | 1.428x | 12/12 | 1.233x |
| chess960_perft_d3 | 0.935x | 1.401x | 12/12 | 1.300x |
| corpus_count | 1.071x | 1.317x | 11/12 | 0.945x |
| corpus_materialize | 0.998x | 1.192x | 12/12 | 1.041x |
| corpus_uci_sorted | 1.031x | 1.562x | 12/12 | 1.376x |
| count | 0.966x | 1.417x | 36/36 | 1.102x |
| fen_parse | 1.002x | 1.229x | 36/36 | 1.061x |
| fen_write_native_ep | 0.975x | 1.650x | 36/36 | 1.313x |
| make_unmake_full | 0.944x | 1.234x | 32/36 | 0.891x |
| materialize | 0.979x | 1.236x | 32/36 | 0.895x |
| perft_bulk_d4 | 0.991x | 1.293x | 35/36 | 0.924x |
| perft_full_d3 | 1.009x | 1.311x | 35/36 | 0.895x |
| polyglot_key | 1.037x | 28.501x | 12/12 | 17.323x |
| polyglot_recompute | 1.339x | 1.365x | 12/12 | 1.169x |
| repetition_key | 0.996x | 20.219x | 12/12 | 15.607x |
| replay_checked_native | 0.955x | 1.088x | 9/12 | 0.981x |
| replay_trusted_native | 1.008x | 0.852x | 5/12 | 0.495x |
| san_parse_all | 0.985x | 1.915x | 36/36 | 1.514x |
| san_render_native | 1.034x | 2.532x | 36/36 | 1.609x |
| snapshot | 0.838x | 0.967x | 12/36 | 0.655x |
| startpos | 1.158x | 1.454x | 5/6 | 0.930x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.495x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.592x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.642x |
| macos-15-native | snapshot | endgame | ferrum | 0.655x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.691x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.696x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.836x |
| ubuntu-24.04-pext | snapshot | tactical | chess | 0.858x |
| ubuntu-24.04-pext | snapshot | promotion | cozy | 0.864x |
| ubuntu-24.04-pext | snapshot | kiwipete | cozy | 0.866x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.866x |
| ubuntu-24.04-pext | snapshot | start | cozy | 0.868x |
| ubuntu-24.04-pext | snapshot | endgame | chess | 0.871x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.891x |
| macos-15-native | materialize | tactical | ultra | 0.895x |
| macos-15-native | perft_full_d3 | promotion | ultra | 0.895x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.924x |
| ubuntu-24.04-arm-native | startpos | start | shakmaty | 0.930x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.937x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.938x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.945x |
| macos-15-native | snapshot | middlegame | ferrum | 0.947x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.948x |
| macos-15-native | snapshot | promotion | ferrum | 0.954x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.958x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.960x |
| ubuntu-24.04-arm-native | snapshot | endgame | chess | 0.960x |
| macos-15-native | apply_children_full | tactical | chess | 0.966x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.967x |
| ubuntu-24.04-native | make_unmake_full | kiwipete | ultra | 0.975x |
| ubuntu-24.04-arm-native | apply_children_full | tactical | chess | 0.978x |
| ubuntu-24.04-arm-native | snapshot | promotion | chess | 0.979x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.981x |
| ubuntu-24.04-portable | snapshot | tactical | chess | 0.981x |
| macos-15-native | snapshot | start | ferrum | 0.983x |
| macos-15-native | materialize | middlegame | ultra | 0.983x |
| windows-2025-native | snapshot | tactical | ferrum | 0.984x |
| windows-2025-native | materialize | kiwipete | ultra | 0.984x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | chess | 0.986x |
| macos-15-native | materialize | promotion | ultra | 0.988x |
| ubuntu-24.04-portable | snapshot | start | chess | 0.988x |
| ubuntu-24.04-arm-native | snapshot | tactical | chess | 0.991x |
| ubuntu-24.04-native | replay_checked_native | seeded | cozy | 0.992x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.995x |
| ubuntu-24.04-native | snapshot | kiwipete | ferrum | 0.996x |
| ubuntu-24.04-native | snapshot | start | ferrum | 0.997x |
| ubuntu-24.04-native | apply_children_full | promotion | cozy | 0.997x |
| ubuntu-24.04-portable | snapshot | endgame | chess | 0.997x |
| ubuntu-24.04-native | snapshot | promotion | ferrum | 0.998x |
| windows-2025-native | snapshot | promotion | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6750 | shakmaty | 10291 | 1.525x |
| ubuntu-24.04-arm-native | 5232 | chess | 8289 | 1.584x |
| ubuntu-24.04-native | 6590 | shakmaty | 10225 | 1.552x |
| ubuntu-24.04-pext | 5435 | shakmaty | 7239 | 1.332x |
| ubuntu-24.04-portable | 8857 | shakmaty | 13225 | 1.493x |
| windows-2025-native | 13600 | shakmaty | 15700 | 1.154x |

Cold wins: 6/6 (separate from native cases).
