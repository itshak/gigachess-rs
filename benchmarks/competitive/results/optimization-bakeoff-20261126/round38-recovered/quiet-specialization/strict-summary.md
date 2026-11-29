| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 78 | 14 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 84 | 84 | 15 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 14 | 87 |
| ubuntu-24.04-portable | 83 | 79 | 12 | 87 |
| windows-2025-native | 85 | 84 | 12 | 87 |
| ALL | 494 | 487 | 79 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.000x | 1.235x | 35/36 | 0.954x |
| chess960_materialize | 1.001x | 1.432x | 12/12 | 1.191x |
| chess960_perft_d3 | 1.041x | 1.552x | 12/12 | 1.337x |
| corpus_count | 1.152x | 1.367x | 12/12 | 1.056x |
| corpus_materialize | 1.047x | 1.156x | 12/12 | 1.040x |
| corpus_uci_sorted | 1.017x | 1.575x | 12/12 | 1.433x |
| count | 1.059x | 1.554x | 36/36 | 1.092x |
| fen_parse | 1.012x | 1.212x | 36/36 | 1.081x |
| fen_write_native_ep | 1.014x | 1.764x | 36/36 | 1.342x |
| make_unmake_full | 0.971x | 1.265x | 35/36 | 0.998x |
| materialize | 1.015x | 1.332x | 33/36 | 0.821x |
| perft_bulk_d4 | 1.068x | 1.367x | 34/36 | 0.957x |
| perft_full_d3 | 1.179x | 1.540x | 36/36 | 1.188x |
| polyglot_key | 1.003x | 30.296x | 12/12 | 16.081x |
| polyglot_recompute | 1.441x | 1.450x | 12/12 | 1.148x |
| repetition_key | 1.030x | 19.749x | 12/12 | 13.931x |
| replay_checked_native | 0.978x | 1.121x | 12/12 | 1.014x |
| replay_trusted_native | 0.981x | 0.790x | 4/12 | 0.549x |
| san_parse_all | 1.007x | 1.883x | 36/36 | 1.290x |
| san_render_native | 1.019x | 2.522x | 36/36 | 1.846x |
| snapshot | 1.006x | 1.104x | 25/36 | 0.787x |
| startpos | 1.056x | 1.146x | 4/6 | 0.998x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.549x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.568x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.582x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.606x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.611x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.653x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.787x |
| macos-15-native | materialize | middlegame | ultra | 0.821x |
| macos-15-native | materialize | tactical | ultra | 0.854x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.921x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.944x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.944x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.952x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.954x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.955x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.957x |
| macos-15-native | materialize | promotion | ultra | 0.958x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.971x |
| macos-15-native | snapshot | tactical | ferrum | 0.971x |
| macos-15-native | snapshot | endgame | ferrum | 0.991x |
| ubuntu-24.04-portable | snapshot | middlegame | chess | 0.996x |
| windows-2025-native | make_unmake_full | promotion | ultra | 0.998x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.998x |
| windows-2025-native | startpos | start | shakmaty | 0.998x |
| ubuntu-24.04-portable | snapshot | kiwipete | chess | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6708 | shakmaty | 10708 | 1.596x |
| ubuntu-24.04-arm-native | 6208 | shakmaty | 9145 | 1.473x |
| ubuntu-24.04-native | 5564 | shakmaty | 7997 | 1.437x |
| ubuntu-24.04-pext | 6284 | shakmaty | 7841 | 1.248x |
| ubuntu-24.04-portable | 8676 | shakmaty | 10299 | 1.187x |
| windows-2025-native | 12700 | shakmaty | 22400 | 1.764x |

Cold wins: 6/6 (separate from native cases).
