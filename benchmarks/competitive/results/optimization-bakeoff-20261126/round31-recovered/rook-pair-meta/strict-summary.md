| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 73 | 70 | 12 | 87 |
| ubuntu-24.04-arm-native | 83 | 76 | 12 | 87 |
| ubuntu-24.04-native | 70 | 65 | 9 | 87 |
| ubuntu-24.04-pext | 74 | 72 | 13 | 87 |
| ubuntu-24.04-portable | 84 | 82 | 12 | 87 |
| windows-2025-native | 78 | 74 | 11 | 87 |
| ALL | 462 | 439 | 69 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.862x | 1.116x | 25/36 | 0.861x |
| chess960_materialize | 0.966x | 1.439x | 12/12 | 1.245x |
| chess960_perft_d3 | 0.915x | 1.412x | 11/12 | 0.999x |
| corpus_count | 1.054x | 1.291x | 11/12 | 0.877x |
| corpus_materialize | 1.029x | 1.224x | 12/12 | 1.087x |
| corpus_uci_sorted | 1.051x | 1.568x | 12/12 | 1.475x |
| count | 0.961x | 1.404x | 36/36 | 1.068x |
| fen_parse | 0.986x | 1.247x | 36/36 | 1.031x |
| fen_write_native_ep | 0.953x | 1.594x | 36/36 | 1.321x |
| make_unmake_full | 0.889x | 1.174x | 26/36 | 0.864x |
| materialize | 0.956x | 1.194x | 35/36 | 0.977x |
| perft_bulk_d4 | 0.959x | 1.277x | 35/36 | 0.809x |
| perft_full_d3 | 0.951x | 1.199x | 28/36 | 0.756x |
| polyglot_key | 1.041x | 26.910x | 12/12 | 17.219x |
| polyglot_recompute | 1.337x | 1.330x | 12/12 | 1.116x |
| repetition_key | 1.039x | 20.765x | 12/12 | 16.071x |
| replay_checked_native | 0.961x | 1.097x | 11/12 | 0.980x |
| replay_trusted_native | 1.072x | 0.916x | 7/12 | 0.560x |
| san_parse_all | 0.976x | 1.915x | 36/36 | 1.355x |
| san_render_native | 1.001x | 2.555x | 36/36 | 1.561x |
| snapshot | 0.840x | 0.999x | 16/36 | 0.837x |
| startpos | 0.958x | 1.160x | 5/6 | 0.575x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.560x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.575x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.596x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.625x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.734x |
| ubuntu-24.04-native | perft_full_d3 | start | ultra | 0.756x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.777x |
| macos-15-native | perft_bulk_d4 | kiwipete | ultra | 0.809x |
| macos-15-native | snapshot | tactical | ferrum | 0.837x |
| ubuntu-24.04-native | perft_full_d3 | promotion | ultra | 0.857x |
| macos-15-native | snapshot | endgame | ferrum | 0.859x |
| ubuntu-24.04-native | apply_children_full | promotion | cozy | 0.861x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.864x |
| ubuntu-24.04-pext | apply_children_full | tactical | cozy | 0.865x |
| ubuntu-24.04-native | perft_full_d3 | kiwipete | ultra | 0.872x |
| ubuntu-24.04-native | corpus_count | lichess300 | ultra | 0.877x |
| ubuntu-24.04-pext | make_unmake_full | kiwipete | ultra | 0.894x |
| ubuntu-24.04-pext | make_unmake_full | promotion | ultra | 0.902x |
| macos-15-native | snapshot | kiwipete | chess | 0.910x |
| ubuntu-24.04-pext | make_unmake_full | middlegame | ultra | 0.910x |
| macos-15-native | perft_full_d3 | promotion | ultra | 0.912x |
| ubuntu-24.04-native | perft_full_d3 | tactical | ultra | 0.917x |
| ubuntu-24.04-native | apply_children_full | tactical | cozy | 0.933x |
| macos-15-native | perft_full_d3 | kiwipete | ultra | 0.940x |
| ubuntu-24.04-arm-native | apply_children_full | tactical | chess | 0.954x |
| macos-15-native | snapshot | middlegame | ferrum | 0.954x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.955x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.961x |
| ubuntu-24.04-native | apply_children_full | kiwipete | cozy | 0.962x |
| macos-15-native | snapshot | promotion | ferrum | 0.964x |
| ubuntu-24.04-native | snapshot | tactical | ferrum | 0.972x |
| macos-15-native | make_unmake_full | promotion | ultra | 0.973x |
| windows-2025-native | apply_children_full | promotion | cozy | 0.973x |
| windows-2025-native | materialize | kiwipete | ultra | 0.977x |
| ubuntu-24.04-native | perft_full_d3 | endgame | ultra | 0.977x |
| ubuntu-24.04-pext | replay_checked_native | seeded | cozy | 0.980x |
| windows-2025-native | make_unmake_full | tactical | ultra | 0.981x |
| ubuntu-24.04-native | perft_full_d3 | middlegame | ultra | 0.984x |
| ubuntu-24.04-native | make_unmake_full | middlegame | ultra | 0.986x |
| ubuntu-24.04-native | apply_children_full | start | chess | 0.989x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.990x |
| ubuntu-24.04-native | make_unmake_full | kiwipete | ultra | 0.991x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.992x |
| windows-2025-native | apply_children_full | tactical | cozy | 0.993x |
| ubuntu-24.04-native | snapshot | start | ferrum | 0.994x |
| ubuntu-24.04-pext | apply_children_full | promotion | cozy | 0.994x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.995x |
| ubuntu-24.04-pext | snapshot | middlegame | ferrum | 0.996x |
| windows-2025-native | snapshot | promotion | ferrum | 0.996x |
| ubuntu-24.04-pext | snapshot | endgame | ferrum | 0.996x |
| macos-15-native | make_unmake_full | tactical | ultra | 0.996x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.999x |
| ubuntu-24.04-pext | snapshot | kiwipete | ferrum | 0.999x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.999x |
| macos-15-native | chess960_perft_d3 | 960_castle | cozy | 0.999x |
| windows-2025-native | snapshot | tactical | ferrum | 0.999x |
| ubuntu-24.04-pext | snapshot | tactical | ferrum | 0.999x |
| windows-2025-native | snapshot | endgame | ferrum | 0.999x |
| ubuntu-24.04-pext | snapshot | start | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 7041 | shakmaty | 14333 | 2.036x |
| ubuntu-24.04-arm-native | 5776 | shakmaty | 7472 | 1.294x |
| ubuntu-24.04-native | 6329 | chess | 9284 | 1.467x |
| ubuntu-24.04-pext | 8322 | shakmaty | 8472 | 1.018x |
| ubuntu-24.04-portable | 6369 | shakmaty | 8032 | 1.261x |
| windows-2025-native | 17500 | shakmaty | 17400 | 0.994x |

Cold wins: 5/6 (separate from native cases).
