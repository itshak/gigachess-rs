| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 14 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 86 | 86 | 13 | 87 |
| ubuntu-24.04-pext | 81 | 79 | 14 | 87 |
| ubuntu-24.04-portable | 84 | 78 | 14 | 87 |
| windows-2025-native | 83 | 79 | 13 | 87 |
| ALL | 492 | 478 | 80 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.006x | 1.267x | 35/36 | 0.908x |
| chess960_materialize | 1.106x | 1.478x | 12/12 | 1.258x |
| chess960_perft_d3 | 1.044x | 1.539x | 12/12 | 1.351x |
| corpus_count | 1.122x | 1.405x | 12/12 | 1.069x |
| corpus_materialize | 1.012x | 1.141x | 12/12 | 1.032x |
| corpus_uci_sorted | 1.027x | 1.499x | 12/12 | 1.311x |
| count | 1.042x | 1.539x | 36/36 | 1.071x |
| fen_parse | 1.011x | 1.217x | 36/36 | 1.057x |
| fen_write_native_ep | 0.983x | 1.737x | 36/36 | 1.154x |
| make_unmake_full | 1.015x | 1.324x | 36/36 | 1.033x |
| materialize | 1.020x | 1.362x | 34/36 | 0.865x |
| perft_bulk_d4 | 1.066x | 1.358x | 35/36 | 0.968x |
| perft_full_d3 | 1.192x | 1.575x | 36/36 | 1.293x |
| polyglot_key | 0.999x | 32.125x | 12/12 | 16.613x |
| polyglot_recompute | 1.458x | 1.449x | 12/12 | 1.231x |
| repetition_key | 1.034x | 20.855x | 12/12 | 14.850x |
| replay_checked_native | 0.986x | 1.145x | 12/12 | 1.007x |
| replay_trusted_native | 1.076x | 0.803x | 4/12 | 0.521x |
| san_parse_all | 1.014x | 1.888x | 36/36 | 1.403x |
| san_render_native | 1.028x | 2.607x | 36/36 | 1.819x |
| snapshot | 1.005x | 1.026x | 18/36 | 0.917x |
| startpos | 1.075x | 1.270x | 6/6 | 1.179x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.521x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.592x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.683x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.686x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.700x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.701x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.715x |
| macos-15-native | materialize | kiwipete | ultra | 0.865x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.908x |
| macos-15-native | snapshot | tactical | ferrum | 0.917x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.949x |
| macos-15-native | materialize | tactical | ultra | 0.951x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.951x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.952x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.952x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.962x |
| macos-15-native | snapshot | middlegame | ferrum | 0.966x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.968x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.969x |
| windows-2025-native | snapshot | endgame | ferrum | 0.992x |
| ubuntu-24.04-pext | snapshot | tactical | cozy | 0.992x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.993x |
| windows-2025-native | snapshot | start | chess | 0.993x |
| ubuntu-24.04-pext | snapshot | kiwipete | cozy | 0.994x |
| windows-2025-native | snapshot | tactical | ferrum | 0.997x |
| ubuntu-24.04-pext | snapshot | start | chess | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5583 | shakmaty | 6459 | 1.157x |
| ubuntu-24.04-arm-native | 6927 | shakmaty | 8144 | 1.176x |
| ubuntu-24.04-native | 9287 | shakmaty | 11892 | 1.280x |
| ubuntu-24.04-pext | 5386 | cozy | 7787 | 1.446x |
| ubuntu-24.04-portable | 5065 | shakmaty | 6911 | 1.364x |
| windows-2025-native | 14400 | shakmaty | 20700 | 1.438x |

Cold wins: 6/6 (separate from native cases).
