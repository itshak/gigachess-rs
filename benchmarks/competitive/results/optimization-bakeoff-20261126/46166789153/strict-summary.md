| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 73 | 12 | 87 |
| ubuntu-24.04-arm-native | 82 | 78 | 12 | 87 |
| ubuntu-24.04-native | 80 | 77 | 10 | 87 |
| ubuntu-24.04-pext | 81 | 78 | 12 | 87 |
| ubuntu-24.04-portable | 79 | 77 | 10 | 87 |
| windows-2025-native | 79 | 78 | 12 | 87 |
| ALL | 479 | 461 | 68 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.019x | 1.253x | 35/36 | 0.947x |
| chess960_materialize | 1.013x | 1.481x | 12/12 | 1.319x |
| chess960_perft_d3 | 1.044x | 1.515x | 12/12 | 1.332x |
| corpus_count | 1.133x | 1.337x | 11/12 | 0.936x |
| corpus_materialize | 1.017x | 1.171x | 12/12 | 1.003x |
| corpus_uci_sorted | 1.016x | 1.534x | 12/12 | 1.351x |
| count | 1.055x | 1.519x | 36/36 | 1.100x |
| fen_parse | 0.971x | 1.182x | 35/36 | 0.979x |
| fen_write_native_ep | 1.020x | 1.645x | 36/36 | 1.366x |
| make_unmake_full | 1.050x | 1.330x | 36/36 | 1.005x |
| materialize | 1.021x | 1.265x | 33/36 | 0.799x |
| perft_bulk_d4 | 1.093x | 1.392x | 35/36 | 0.931x |
| perft_full_d3 | 1.082x | 1.399x | 35/36 | 0.902x |
| polyglot_key | 1.047x | 29.870x | 12/12 | 17.539x |
| polyglot_recompute | 1.410x | 1.377x | 12/12 | 1.082x |
| repetition_key | 0.953x | 18.440x | 12/12 | 12.643x |
| replay_checked_native | 0.946x | 1.082x | 8/12 | 0.979x |
| replay_trusted_native | 0.965x | 0.755x | 3/12 | 0.494x |
| san_parse_all | 0.991x | 1.843x | 36/36 | 1.366x |
| san_render_native | 1.011x | 2.538x | 36/36 | 1.813x |
| snapshot | 0.844x | 0.989x | 14/36 | 0.891x |
| startpos | 0.911x | 1.160x | 6/6 | 1.080x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.494x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.524x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.566x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.646x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.658x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.660x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.759x |
| macos-15-native | materialize | kiwipete | ultra | 0.799x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.812x |
| ubuntu-24.04-arm-native | snapshot | endgame | chess | 0.891x |
| windows-2025-native | snapshot | tactical | ferrum | 0.892x |
| macos-15-native | materialize | middlegame | ultra | 0.899x |
| macos-15-native | perft_full_d3 | promotion | ultra | 0.902x |
| windows-2025-native | snapshot | start | ferrum | 0.907x |
| windows-2025-native | snapshot | promotion | ferrum | 0.911x |
| macos-15-native | materialize | tactical | ultra | 0.920x |
| windows-2025-native | snapshot | endgame | ferrum | 0.924x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.930x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.931x |
| ubuntu-24.04-pext | snapshot | start | ferrum | 0.933x |
| ubuntu-24.04-portable | corpus_count | lichess300 | ultra | 0.936x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.937x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.940x |
| macos-15-native | snapshot | start | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | cozy | 0.947x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.947x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.979x |
| macos-15-native | fen_parse | tactical | ferrum | 0.979x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.981x |
| ubuntu-24.04-pext | replay_checked_native | seeded | cozy | 0.982x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.985x |
| ubuntu-24.04-pext | snapshot | middlegame | ferrum | 0.992x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.994x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.996x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.997x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.998x |
| ubuntu-24.04-native | snapshot | middlegame | ferrum | 0.998x |
| ubuntu-24.04-native | snapshot | kiwipete | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.999x |
| ubuntu-24.04-native | snapshot | promotion | ferrum | 0.999x |
| ubuntu-24.04-native | snapshot | tactical | ferrum | 1.000x |
| ubuntu-24.04-pext | snapshot | kiwipete | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3542 | ferrum | 8875 | 2.506x |
| ubuntu-24.04-arm-native | 4351 | shakmaty | 8080 | 1.857x |
| ubuntu-24.04-native | 4960 | shakmaty | 7723 | 1.557x |
| ubuntu-24.04-pext | 7224 | shakmaty | 11311 | 1.566x |
| ubuntu-24.04-portable | 6470 | ferrum | 10666 | 1.649x |
| windows-2025-native | 13600 | shakmaty | 16200 | 1.191x |

Cold wins: 6/6 (separate from native cases).
