| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 14 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 85 | 15 | 87 |
| ubuntu-24.04-pext | 80 | 78 | 12 | 87 |
| ubuntu-24.04-portable | 86 | 83 | 11 | 87 |
| windows-2025-native | 81 | 79 | 14 | 87 |
| ALL | 490 | 481 | 78 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.027x | 1.307x | 35/36 | 0.888x |
| chess960_materialize | 0.962x | 1.501x | 12/12 | 1.227x |
| chess960_perft_d3 | 0.988x | 1.526x | 12/12 | 1.338x |
| corpus_count | 1.152x | 1.388x | 12/12 | 1.082x |
| corpus_materialize | 1.023x | 1.164x | 12/12 | 1.062x |
| corpus_uci_sorted | 1.033x | 1.544x | 12/12 | 1.367x |
| count | 1.056x | 1.554x | 36/36 | 1.125x |
| fen_parse | 1.039x | 1.206x | 35/36 | 0.921x |
| fen_write_native_ep | 1.032x | 1.778x | 36/36 | 1.450x |
| make_unmake_full | 1.011x | 1.327x | 36/36 | 1.050x |
| materialize | 1.008x | 1.362x | 35/36 | 0.749x |
| perft_bulk_d4 | 1.046x | 1.365x | 35/36 | 0.945x |
| perft_full_d3 | 1.192x | 1.567x | 36/36 | 1.206x |
| polyglot_key | 0.989x | 30.944x | 12/12 | 16.191x |
| polyglot_recompute | 1.505x | 1.489x | 12/12 | 1.164x |
| repetition_key | 1.036x | 20.610x | 12/12 | 14.040x |
| replay_checked_native | 0.983x | 1.161x | 12/12 | 1.087x |
| replay_trusted_native | 0.999x | 0.805x | 4/12 | 0.537x |
| san_parse_all | 0.983x | 1.872x | 36/36 | 1.444x |
| san_render_native | 1.013x | 2.574x | 36/36 | 1.802x |
| snapshot | 0.986x | 1.011x | 17/36 | 0.670x |
| startpos | 0.960x | 1.239x | 5/6 | 0.995x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.537x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.581x |
| macos-15-native | snapshot | promotion | ferrum | 0.670x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.685x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.710x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.714x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.718x |
| macos-15-native | materialize | kiwipete | ultra | 0.749x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.785x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.799x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.888x |
| windows-2025-native | fen_parse | tactical | ultra | 0.921x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.938x |
| macos-15-native | snapshot | middlegame | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.943x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.943x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.945x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.953x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.957x |
| windows-2025-native | snapshot | endgame | ferrum | 0.975x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.977x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.980x |
| windows-2025-native | snapshot | start | chess | 0.985x |
| ubuntu-24.04-pext | snapshot | endgame | cozy | 0.985x |
| windows-2025-native | snapshot | middlegame | chess | 0.987x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.989x |
| macos-15-native | snapshot | endgame | ferrum | 0.993x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.995x |
| ubuntu-24.04-pext | snapshot | tactical | chess | 0.999x |
| windows-2025-native | snapshot | kiwipete | chess | 1.000x |
| ubuntu-24.04-pext | snapshot | promotion | cozy | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5875 | shakmaty | 6083 | 1.035x |
| ubuntu-24.04-arm-native | 5863 | shakmaty | 9511 | 1.622x |
| ubuntu-24.04-native | 5295 | shakmaty | 7456 | 1.408x |
| ubuntu-24.04-pext | 6440 | shakmaty | 7023 | 1.091x |
| ubuntu-24.04-portable | 8586 | shakmaty | 10530 | 1.226x |
| windows-2025-native | 20000 | shakmaty | 29300 | 1.465x |

Cold wins: 6/6 (separate from native cases).
