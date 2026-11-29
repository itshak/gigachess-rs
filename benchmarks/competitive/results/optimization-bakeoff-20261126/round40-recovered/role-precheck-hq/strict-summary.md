| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 77 | 76 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 77 | 12 | 87 |
| ubuntu-24.04-native | 85 | 83 | 15 | 87 |
| ubuntu-24.04-pext | 80 | 76 | 11 | 87 |
| ubuntu-24.04-portable | 75 | 75 | 14 | 87 |
| windows-2025-native | 82 | 77 | 12 | 87 |
| ALL | 477 | 464 | 76 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.856x | 1.123x | 30/36 | 0.951x |
| chess960_materialize | 1.036x | 1.530x | 12/12 | 1.224x |
| chess960_perft_d3 | 0.991x | 1.488x | 12/12 | 1.175x |
| corpus_count | 1.074x | 1.365x | 12/12 | 1.054x |
| corpus_materialize | 0.985x | 1.204x | 12/12 | 1.063x |
| corpus_uci_sorted | 0.959x | 1.494x | 12/12 | 1.317x |
| count | 1.035x | 1.525x | 36/36 | 1.124x |
| fen_parse | 1.046x | 1.196x | 35/36 | 0.936x |
| fen_write_native_ep | 0.984x | 1.714x | 36/36 | 1.187x |
| make_unmake_full | 0.900x | 1.212x | 35/36 | 0.984x |
| materialize | 1.021x | 1.299x | 34/36 | 0.824x |
| perft_bulk_d4 | 1.024x | 1.347x | 34/36 | 0.948x |
| perft_full_d3 | 1.204x | 1.542x | 36/36 | 1.262x |
| polyglot_key | 0.994x | 28.680x | 12/12 | 16.519x |
| polyglot_recompute | 1.324x | 1.377x | 12/12 | 1.144x |
| repetition_key | 1.003x | 20.631x | 12/12 | 14.537x |
| replay_checked_native | 0.926x | 1.074x | 10/12 | 0.951x |
| replay_trusted_native | 0.813x | 0.710x | 2/12 | 0.521x |
| san_parse_all | 0.970x | 1.946x | 36/36 | 1.429x |
| san_render_native | 0.947x | 2.520x | 36/36 | 1.621x |
| snapshot | 0.990x | 1.027x | 15/36 | 0.911x |
| startpos | 1.043x | 1.261x | 6/6 | 1.200x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.521x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.549x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.567x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.574x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.578x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.628x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.681x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.770x |
| macos-15-native | materialize | tactical | ultra | 0.824x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.877x |
| macos-15-native | snapshot | tactical | ferrum | 0.911x |
| macos-15-native | materialize | middlegame | ultra | 0.923x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.931x |
| macos-15-native | fen_parse | kiwipete | cozy | 0.936x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.948x |
| macos-15-native | apply_children_full | tactical | chess | 0.951x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.951x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.953x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.955x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.958x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.958x |
| ubuntu-24.04-portable | apply_children_full | promotion | ferrum | 0.959x |
| ubuntu-24.04-portable | apply_children_full | tactical | chess | 0.960x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.961x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.964x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.968x |
| macos-15-native | perft_bulk_d4 | kiwipete | ultra | 0.968x |
| macos-15-native | snapshot | endgame | ferrum | 0.969x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.970x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.973x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.973x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.973x |
| ubuntu-24.04-portable | apply_children_full | kiwipete | chess | 0.977x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.983x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.984x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.985x |
| ubuntu-24.04-pext | snapshot | promotion | chess | 0.986x |
| ubuntu-24.04-pext | snapshot | start | cozy | 0.990x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.991x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.992x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.995x |
| macos-15-native | snapshot | promotion | ferrum | 0.996x |
| windows-2025-native | snapshot | tactical | chess | 0.996x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.997x |
| ubuntu-24.04-portable | apply_children_full | start | chess | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6333 | shakmaty | 10417 | 1.645x |
| ubuntu-24.04-arm-native | 6313 | shakmaty | 8113 | 1.285x |
| ubuntu-24.04-native | 6029 | shakmaty | 10205 | 1.693x |
| ubuntu-24.04-pext | 5848 | shakmaty | 6696 | 1.145x |
| ubuntu-24.04-portable | 6210 | shakmaty | 8433 | 1.358x |
| windows-2025-native | 17000 | shakmaty | 23600 | 1.388x |

Cold wins: 6/6 (separate from native cases).
