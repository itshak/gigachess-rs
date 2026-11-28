| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 76 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 81 | 81 | 12 | 87 |
| ubuntu-24.04-pext | 79 | 78 | 11 | 87 |
| ubuntu-24.04-portable | 85 | 80 | 12 | 87 |
| windows-2025-native | 86 | 84 | 12 | 87 |
| ALL | 488 | 478 | 71 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.007x | 1.274x | 36/36 | 1.019x |
| chess960_materialize | 0.986x | 1.475x | 12/12 | 1.229x |
| chess960_perft_d3 | 1.017x | 1.557x | 12/12 | 1.355x |
| corpus_count | 1.118x | 1.378x | 12/12 | 1.061x |
| corpus_materialize | 1.017x | 1.191x | 12/12 | 1.061x |
| corpus_uci_sorted | 1.000x | 1.551x | 12/12 | 1.321x |
| count | 1.045x | 1.537x | 36/36 | 1.129x |
| fen_parse | 1.013x | 1.221x | 36/36 | 1.076x |
| fen_write_native_ep | 1.004x | 1.721x | 36/36 | 1.428x |
| make_unmake_full | 1.022x | 1.325x | 36/36 | 1.053x |
| materialize | 1.009x | 1.274x | 33/36 | 0.949x |
| perft_bulk_d4 | 1.054x | 1.376x | 35/36 | 0.975x |
| perft_full_d3 | 1.226x | 1.579x | 36/36 | 1.288x |
| polyglot_key | 1.017x | 26.988x | 12/12 | 16.245x |
| polyglot_recompute | 1.377x | 1.394x | 12/12 | 1.152x |
| repetition_key | 1.015x | 19.684x | 12/12 | 14.036x |
| replay_checked_native | 1.022x | 1.140x | 12/12 | 1.042x |
| replay_trusted_native | 0.989x | 0.863x | 5/12 | 0.521x |
| san_parse_all | 1.012x | 1.937x | 36/36 | 1.397x |
| san_render_native | 0.985x | 2.467x | 36/36 | 1.505x |
| snapshot | 0.909x | 0.947x | 14/36 | 0.647x |
| startpos | 1.002x | 1.165x | 5/6 | 0.990x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.521x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.592x |
| ubuntu-24.04-native | snapshot | kiwipete | ferrum | 0.647x |
| ubuntu-24.04-native | snapshot | tactical | cozy | 0.654x |
| ubuntu-24.04-native | snapshot | middlegame | chess | 0.655x |
| ubuntu-24.04-native | snapshot | endgame | cozy | 0.660x |
| ubuntu-24.04-native | snapshot | start | chess | 0.661x |
| ubuntu-24.04-native | snapshot | promotion | chess | 0.661x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.675x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.716x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.732x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.786x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.935x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.940x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | promotion | chess | 0.946x |
| macos-15-native | snapshot | tactical | ferrum | 0.947x |
| macos-15-native | materialize | kiwipete | ultra | 0.949x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.950x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.954x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.975x |
| macos-15-native | snapshot | start | ferrum | 0.985x |
| macos-15-native | materialize | middlegame | ultra | 0.987x |
| ubuntu-24.04-pext | snapshot | promotion | chess | 0.987x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.990x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.991x |
| macos-15-native | materialize | tactical | ultra | 0.993x |
| macos-15-native | snapshot | endgame | ferrum | 0.994x |
| ubuntu-24.04-pext | snapshot | endgame | chess | 0.997x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.998x |
| ubuntu-24.04-pext | snapshot | tactical | cozy | 0.998x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.999x |
| ubuntu-24.04-portable | snapshot | start | chess | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5541 | shakmaty | 10625 | 1.918x |
| ubuntu-24.04-arm-native | 6599 | shakmaty | 8520 | 1.291x |
| ubuntu-24.04-native | 6961 | shakmaty | 9885 | 1.420x |
| ubuntu-24.04-pext | 5074 | shakmaty | 7401 | 1.459x |
| ubuntu-24.04-portable | 8165 | shakmaty | 9948 | 1.218x |
| windows-2025-native | 14200 | shakmaty | 19300 | 1.359x |

Cold wins: 6/6 (separate from native cases).
