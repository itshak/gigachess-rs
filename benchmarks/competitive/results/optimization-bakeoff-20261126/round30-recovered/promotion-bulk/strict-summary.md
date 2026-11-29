| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 76 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 84 | 83 | 9 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 12 | 87 |
| ubuntu-24.04-portable | 81 | 80 | 11 | 87 |
| windows-2025-native | 83 | 80 | 14 | 87 |
| ALL | 490 | 482 | 70 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.025x | 1.320x | 35/36 | 0.986x |
| chess960_materialize | 0.984x | 1.436x | 12/12 | 1.263x |
| chess960_perft_d3 | 1.043x | 1.531x | 12/12 | 1.354x |
| corpus_count | 1.148x | 1.312x | 10/12 | 0.926x |
| corpus_materialize | 1.073x | 1.187x | 12/12 | 1.072x |
| corpus_uci_sorted | 1.013x | 1.509x | 12/12 | 1.365x |
| count | 1.081x | 1.538x | 36/36 | 1.230x |
| fen_parse | 1.075x | 1.231x | 36/36 | 1.015x |
| fen_write_native_ep | 1.028x | 1.629x | 36/36 | 1.292x |
| make_unmake_full | 1.036x | 1.309x | 35/36 | 0.997x |
| materialize | 0.988x | 1.245x | 33/36 | 0.943x |
| perft_bulk_d4 | 1.091x | 1.339x | 35/36 | 0.955x |
| perft_full_d3 | 1.231x | 1.593x | 36/36 | 1.293x |
| polyglot_key | 1.034x | 32.421x | 12/12 | 16.999x |
| polyglot_recompute | 1.461x | 1.472x | 12/12 | 1.205x |
| repetition_key | 1.042x | 22.341x | 12/12 | 15.057x |
| replay_checked_native | 1.009x | 1.195x | 12/12 | 1.049x |
| replay_trusted_native | 1.005x | 0.748x | 3/12 | 0.518x |
| san_parse_all | 1.035x | 1.848x | 36/36 | 1.358x |
| san_render_native | 1.037x | 2.624x | 36/36 | 1.883x |
| snapshot | 1.022x | 1.086x | 21/36 | 0.818x |
| startpos | 1.059x | 1.235x | 6/6 | 1.119x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.518x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.554x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.560x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.593x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.675x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.695x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.700x |
| windows-2025-native | snapshot | promotion | ferrum | 0.818x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.828x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.918x |
| ubuntu-24.04-native | corpus_count | lichess300 | ultra | 0.926x |
| ubuntu-24.04-portable | corpus_count | lichess300 | ultra | 0.942x |
| ubuntu-24.04-portable | materialize | promotion | ultra | 0.943x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.943x |
| macos-15-native | snapshot | tactical | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.945x |
| ubuntu-24.04-portable | materialize | kiwipete | ultra | 0.947x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.954x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.955x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.959x |
| macos-15-native | snapshot | start | ferrum | 0.970x |
| ubuntu-24.04-portable | materialize | tactical | ultra | 0.971x |
| windows-2025-native | snapshot | kiwipete | chess | 0.984x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.986x |
| macos-15-native | snapshot | endgame | ferrum | 0.996x |
| macos-15-native | snapshot | promotion | ferrum | 0.997x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.997x |
| windows-2025-native | snapshot | endgame | ferrum | 0.997x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.997x |
| macos-15-native | snapshot | middlegame | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4125 | shakmaty | 5333 | 1.293x |
| ubuntu-24.04-arm-native | 6456 | shakmaty | 6936 | 1.074x |
| ubuntu-24.04-native | 7080 | shakmaty | 9234 | 1.304x |
| ubuntu-24.04-pext | 4989 | shakmaty | 6420 | 1.287x |
| ubuntu-24.04-portable | 7081 | shakmaty | 8994 | 1.270x |
| windows-2025-native | 15400 | shakmaty | 20800 | 1.351x |

Cold wins: 6/6 (separate from native cases).
