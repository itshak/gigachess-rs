| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 84 | 83 | 12 | 87 |
| ubuntu-24.04-pext | 81 | 77 | 14 | 87 |
| ubuntu-24.04-portable | 85 | 80 | 12 | 87 |
| windows-2025-native | 84 | 82 | 12 | 87 |
| ALL | 492 | 478 | 74 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.957x | 1.206x | 33/36 | 0.924x |
| chess960_materialize | 0.992x | 1.484x | 12/12 | 1.318x |
| chess960_perft_d3 | 0.999x | 1.536x | 12/12 | 1.341x |
| corpus_count | 1.114x | 1.324x | 11/12 | 0.832x |
| corpus_materialize | 1.015x | 1.191x | 12/12 | 1.075x |
| corpus_uci_sorted | 0.971x | 1.504x | 12/12 | 1.230x |
| count | 1.035x | 1.537x | 36/36 | 1.095x |
| fen_parse | 0.974x | 1.206x | 36/36 | 1.031x |
| fen_write_native_ep | 0.998x | 1.719x | 36/36 | 1.302x |
| make_unmake_full | 0.961x | 1.292x | 36/36 | 1.006x |
| materialize | 1.018x | 1.314x | 34/36 | 0.831x |
| perft_bulk_d4 | 1.044x | 1.358x | 34/36 | 0.960x |
| perft_full_d3 | 1.178x | 1.542x | 36/36 | 1.187x |
| polyglot_key | 1.026x | 30.114x | 12/12 | 16.496x |
| polyglot_recompute | 1.349x | 1.422x | 12/12 | 1.185x |
| repetition_key | 0.962x | 20.181x | 12/12 | 14.203x |
| replay_checked_native | 0.989x | 1.147x | 12/12 | 1.020x |
| replay_trusted_native | 0.957x | 0.789x | 2/12 | 0.538x |
| san_parse_all | 0.978x | 1.849x | 36/36 | 1.472x |
| san_render_native | 0.994x | 2.597x | 36/36 | 1.872x |
| snapshot | 1.000x | 1.064x | 25/36 | 0.857x |
| startpos | 0.997x | 1.151x | 5/6 | 0.864x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.538x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.571x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.648x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.665x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.682x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.700x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.701x |
| macos-15-native | materialize | kiwipete | ultra | 0.831x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.832x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.857x |
| windows-2025-native | startpos | start | shakmaty | 0.864x |
| macos-15-native | materialize | tactical | ultra | 0.917x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.924x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.929x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.933x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.933x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.938x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.943x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.957x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.960x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.965x |
| ubuntu-24.04-native | replay_trusted_native | seeded | shakmaty | 0.968x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.977x |
| macos-15-native | apply_children_full | endgame | shakmaty | 0.987x |
| ubuntu-24.04-pext | snapshot | promotion | chess | 0.993x |
| ubuntu-24.04-pext | snapshot | start | chess | 0.997x |
| windows-2025-native | apply_children_full | tactical | cozy | 0.998x |
| ubuntu-24.04-pext | snapshot | endgame | chess | 0.999x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3958 | shakmaty | 8084 | 2.042x |
| ubuntu-24.04-arm-native | 6520 | shakmaty | 8368 | 1.283x |
| ubuntu-24.04-native | 7622 | shakmaty | 8960 | 1.176x |
| ubuntu-24.04-pext | 5793 | shakmaty | 8710 | 1.504x |
| ubuntu-24.04-portable | 7654 | shakmaty | 11461 | 1.497x |
| windows-2025-native | 11100 | shakmaty | 15700 | 1.414x |

Cold wins: 6/6 (separate from native cases).
