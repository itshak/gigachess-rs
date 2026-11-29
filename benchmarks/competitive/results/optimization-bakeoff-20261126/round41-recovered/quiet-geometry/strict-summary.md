| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 76 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 84 | 82 | 10 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 13 | 87 |
| ubuntu-24.04-portable | 83 | 77 | 11 | 87 |
| windows-2025-native | 85 | 83 | 12 | 87 |
| ALL | 493 | 480 | 70 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.987x | 1.279x | 35/36 | 0.961x |
| chess960_materialize | 0.995x | 1.449x | 12/12 | 1.230x |
| chess960_perft_d3 | 0.996x | 1.503x | 12/12 | 1.346x |
| corpus_count | 1.137x | 1.371x | 11/12 | 0.932x |
| corpus_materialize | 1.005x | 1.145x | 12/12 | 1.015x |
| corpus_uci_sorted | 1.001x | 1.524x | 12/12 | 1.291x |
| count | 1.059x | 1.530x | 36/36 | 1.069x |
| fen_parse | 1.039x | 1.198x | 36/36 | 1.024x |
| fen_write_native_ep | 1.017x | 1.757x | 36/36 | 1.426x |
| make_unmake_full | 0.966x | 1.249x | 36/36 | 1.006x |
| materialize | 1.002x | 1.336x | 34/36 | 0.985x |
| perft_bulk_d4 | 1.061x | 1.329x | 34/36 | 0.943x |
| perft_full_d3 | 1.204x | 1.550x | 36/36 | 1.302x |
| polyglot_key | 1.026x | 34.433x | 12/12 | 15.978x |
| polyglot_recompute | 1.509x | 1.504x | 12/12 | 1.195x |
| repetition_key | 1.122x | 22.563x | 12/12 | 14.411x |
| replay_checked_native | 0.943x | 1.104x | 11/12 | 0.985x |
| replay_trusted_native | 0.901x | 0.681x | 4/12 | 0.432x |
| san_parse_all | 1.013x | 1.877x | 36/36 | 1.357x |
| san_render_native | 1.011x | 2.594x | 36/36 | 1.847x |
| snapshot | 1.005x | 1.150x | 23/36 | 0.943x |
| startpos | 0.972x | 1.144x | 5/6 | 0.998x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.432x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.493x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.500x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.531x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.548x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.557x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.609x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.823x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.932x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.943x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.943x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.950x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.961x |
| macos-15-native | snapshot | start | ferrum | 0.975x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.979x |
| macos-15-native | materialize | kiwipete | ultra | 0.985x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.985x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.994x |
| macos-15-native | snapshot | middlegame | ferrum | 0.995x |
| macos-15-native | snapshot | promotion | ferrum | 0.996x |
| macos-15-native | snapshot | endgame | ferrum | 0.998x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.998x |
| macos-15-native | materialize | middlegame | ultra | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.999x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3667 | ferrum | 6625 | 1.807x |
| ubuntu-24.04-arm-native | 7647 | shakmaty | 10495 | 1.372x |
| ubuntu-24.04-native | 6629 | shakmaty | 8371 | 1.263x |
| ubuntu-24.04-pext | 7203 | shakmaty | 9097 | 1.263x |
| ubuntu-24.04-portable | 5746 | shakmaty | 7323 | 1.274x |
| windows-2025-native | 8700 | shakmaty | 13100 | 1.506x |

Cold wins: 6/6 (separate from native cases).
