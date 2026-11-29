| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 75 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 13 | 87 |
| ubuntu-24.04-native | 84 | 82 | 10 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 12 | 87 |
| ubuntu-24.04-portable | 79 | 79 | 12 | 87 |
| windows-2025-native | 84 | 83 | 12 | 87 |
| ALL | 489 | 482 | 71 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.988x | 1.252x | 36/36 | 1.071x |
| chess960_materialize | 1.001x | 1.468x | 12/12 | 1.232x |
| chess960_perft_d3 | 1.024x | 1.512x | 12/12 | 1.302x |
| corpus_count | 1.107x | 1.349x | 11/12 | 0.914x |
| corpus_materialize | 0.986x | 1.148x | 12/12 | 1.023x |
| corpus_uci_sorted | 0.987x | 1.503x | 12/12 | 1.336x |
| count | 1.062x | 1.542x | 36/36 | 1.089x |
| fen_parse | 1.054x | 1.227x | 36/36 | 1.056x |
| fen_write_native_ep | 1.015x | 1.720x | 36/36 | 1.428x |
| make_unmake_full | 0.973x | 1.274x | 36/36 | 1.026x |
| materialize | 1.022x | 1.346x | 33/36 | 0.935x |
| perft_bulk_d4 | 1.070x | 1.332x | 34/36 | 0.951x |
| perft_full_d3 | 1.181x | 1.529x | 36/36 | 1.236x |
| polyglot_key | 0.965x | 33.968x | 12/12 | 16.381x |
| polyglot_recompute | 1.438x | 1.483x | 12/12 | 1.164x |
| repetition_key | 0.989x | 20.536x | 12/12 | 14.039x |
| replay_checked_native | 0.943x | 1.103x | 11/12 | 0.967x |
| replay_trusted_native | 0.926x | 0.714x | 3/12 | 0.419x |
| san_parse_all | 1.011x | 1.872x | 36/36 | 1.350x |
| san_render_native | 1.005x | 2.588x | 36/36 | 1.851x |
| snapshot | 1.010x | 1.132x | 21/36 | 0.919x |
| startpos | 1.019x | 1.145x | 4/6 | 0.997x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.419x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.528x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.541x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.564x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.587x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.618x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.624x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.870x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.914x |
| macos-15-native | snapshot | endgame | ferrum | 0.919x |
| macos-15-native | materialize | kiwipete | ultra | 0.935x |
| ubuntu-24.04-arm-native | snapshot | endgame | chess | 0.941x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.947x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.948x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.950x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.951x |
| macos-15-native | materialize | tactical | ultra | 0.958x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.967x |
| macos-15-native | replay_checked_native | lichess300 | cozy | 0.967x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.970x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.971x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.971x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.973x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.980x |
| macos-15-native | snapshot | promotion | ferrum | 0.982x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.992x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.997x |
| windows-2025-native | startpos | start | shakmaty | 0.998x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.998x |
| macos-15-native | materialize | middlegame | ultra | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6375 | shakmaty | 10375 | 1.627x |
| ubuntu-24.04-arm-native | 6415 | shakmaty | 9440 | 1.472x |
| ubuntu-24.04-native | 5629 | shakmaty | 8597 | 1.527x |
| ubuntu-24.04-pext | 6493 | shakmaty | 6989 | 1.076x |
| ubuntu-24.04-portable | 7775 | shakmaty | 9607 | 1.236x |
| windows-2025-native | 13900 | shakmaty | 18400 | 1.324x |

Cold wins: 6/6 (separate from native cases).
