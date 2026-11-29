| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 73 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 11 | 87 |
| ubuntu-24.04-native | 85 | 84 | 16 | 87 |
| ubuntu-24.04-pext | 81 | 80 | 10 | 87 |
| ubuntu-24.04-portable | 81 | 81 | 15 | 87 |
| windows-2025-native | 81 | 79 | 12 | 87 |
| ALL | 485 | 476 | 76 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.999x | 1.279x | 35/36 | 0.929x |
| chess960_materialize | 0.998x | 1.429x | 12/12 | 1.192x |
| chess960_perft_d3 | 0.964x | 1.497x | 12/12 | 1.383x |
| corpus_count | 1.151x | 1.336x | 12/12 | 1.071x |
| corpus_materialize | 0.993x | 1.151x | 12/12 | 1.034x |
| corpus_uci_sorted | 0.988x | 1.497x | 12/12 | 1.365x |
| count | 0.940x | 1.376x | 36/36 | 1.054x |
| fen_parse | 0.966x | 1.167x | 31/36 | 0.927x |
| fen_write_native_ep | 1.017x | 1.757x | 36/36 | 1.428x |
| make_unmake_full | 0.996x | 1.320x | 36/36 | 1.042x |
| materialize | 0.968x | 1.298x | 34/36 | 0.899x |
| perft_bulk_d4 | 1.022x | 1.293x | 35/36 | 0.966x |
| perft_full_d3 | 1.201x | 1.614x | 36/36 | 1.274x |
| polyglot_key | 0.967x | 31.078x | 12/12 | 16.671x |
| polyglot_recompute | 1.352x | 1.446x | 12/12 | 1.127x |
| repetition_key | 0.939x | 20.426x | 12/12 | 14.166x |
| replay_checked_native | 1.001x | 1.150x | 12/12 | 1.026x |
| replay_trusted_native | 1.067x | 0.810x | 5/12 | 0.560x |
| san_parse_all | 1.026x | 1.923x | 36/36 | 1.518x |
| san_render_native | 0.993x | 2.596x | 36/36 | 1.677x |
| snapshot | 0.994x | 1.033x | 16/36 | 0.904x |
| startpos | 0.965x | 1.174x | 5/6 | 0.955x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.560x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.587x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.652x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.665x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.675x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.704x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.744x |
| macos-15-native | materialize | kiwipete | ultra | 0.899x |
| macos-15-native | snapshot | tactical | ferrum | 0.904x |
| ubuntu-24.04-pext | fen_parse | kiwipete | ultra | 0.927x |
| macos-15-native | apply_children_full | tactical | chess | 0.929x |
| macos-15-native | snapshot | start | ferrum | 0.929x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.946x |
| ubuntu-24.04-pext | fen_parse | tactical | ultra | 0.951x |
| ubuntu-24.04-pext | fen_parse | middlegame | ultra | 0.953x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.954x |
| macos-15-native | startpos | start | shakmaty | 0.955x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.956x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.957x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.958x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.962x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.966x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.966x |
| ubuntu-24.04-pext | fen_parse | promotion | ultra | 0.966x |
| ubuntu-24.04-pext | fen_parse | start | ultra | 0.972x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.972x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.976x |
| macos-15-native | materialize | tactical | ultra | 0.977x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.979x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.984x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.984x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.985x |
| windows-2025-native | snapshot | tactical | chess | 0.993x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.994x |
| windows-2025-native | snapshot | endgame | cozy | 0.994x |
| windows-2025-native | snapshot | start | ferrum | 0.996x |
| windows-2025-native | snapshot | middlegame | chess | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4750 | shakmaty | 7250 | 1.526x |
| ubuntu-24.04-arm-native | 6448 | shakmaty | 8615 | 1.336x |
| ubuntu-24.04-native | 4822 | shakmaty | 7600 | 1.576x |
| ubuntu-24.04-pext | 8158 | shakmaty | 9489 | 1.163x |
| ubuntu-24.04-portable | 7251 | shakmaty | 10375 | 1.431x |
| windows-2025-native | 14700 | shakmaty | 21700 | 1.476x |

Cold wins: 6/6 (separate from native cases).
