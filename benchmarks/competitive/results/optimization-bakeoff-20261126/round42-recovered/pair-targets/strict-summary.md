| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 77 | 77 | 13 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 81 | 78 | 16 | 87 |
| ubuntu-24.04-pext | 82 | 80 | 11 | 87 |
| ubuntu-24.04-portable | 79 | 75 | 14 | 87 |
| windows-2025-native | 81 | 77 | 12 | 87 |
| ALL | 478 | 465 | 78 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.965x | 1.253x | 35/36 | 0.946x |
| chess960_materialize | 1.020x | 1.492x | 12/12 | 1.334x |
| chess960_perft_d3 | 1.020x | 1.523x | 12/12 | 1.339x |
| corpus_count | 1.118x | 1.361x | 11/12 | 0.953x |
| corpus_materialize | 1.035x | 1.205x | 12/12 | 1.090x |
| corpus_uci_sorted | 1.017x | 1.510x | 12/12 | 1.395x |
| count | 1.045x | 1.559x | 36/36 | 1.144x |
| fen_parse | 1.009x | 1.156x | 34/36 | 0.933x |
| fen_write_native_ep | 1.009x | 1.739x | 36/36 | 1.448x |
| make_unmake_full | 0.936x | 1.243x | 34/36 | 0.995x |
| materialize | 1.018x | 1.384x | 36/36 | 1.048x |
| perft_bulk_d4 | 1.053x | 1.341x | 34/36 | 0.954x |
| perft_full_d3 | 1.170x | 1.563x | 36/36 | 1.273x |
| polyglot_key | 1.000x | 30.818x | 12/12 | 16.836x |
| polyglot_recompute | 1.468x | 1.477x | 12/12 | 1.142x |
| repetition_key | 1.024x | 20.584x | 12/12 | 14.886x |
| replay_checked_native | 0.995x | 1.151x | 11/12 | 0.991x |
| replay_trusted_native | 0.901x | 0.722x | 3/12 | 0.497x |
| san_parse_all | 0.992x | 1.879x | 36/36 | 1.374x |
| san_render_native | 1.008x | 2.610x | 36/36 | 1.819x |
| snapshot | 0.998x | 1.026x | 11/36 | 0.853x |
| startpos | 1.022x | 1.216x | 5/6 | 0.999x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.497x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.550x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.590x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.596x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.603x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.620x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.623x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.811x |
| windows-2025-native | snapshot | endgame | ferrum | 0.853x |
| macos-15-native | snapshot | start | ferrum | 0.910x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.931x |
| macos-15-native | fen_parse | promotion | cozy | 0.933x |
| windows-2025-native | snapshot | start | chess | 0.933x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.944x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.951x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.952x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.952x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.953x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.953x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.953x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.954x |
| macos-15-native | fen_parse | start | ferrum | 0.955x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.971x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.982x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.983x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.983x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.984x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.987x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.991x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.995x |
| ubuntu-24.04-pext | make_unmake_full | promotion | ultra | 0.995x |
| windows-2025-native | snapshot | tactical | ferrum | 0.995x |
| macos-15-native | snapshot | endgame | ferrum | 0.996x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.997x |
| macos-15-native | snapshot | tactical | ferrum | 0.998x |
| macos-15-native | snapshot | middlegame | ferrum | 0.999x |
| ubuntu-24.04-pext | make_unmake_full | middlegame | ultra | 0.999x |
| ubuntu-24.04-native | snapshot | start | chess | 0.999x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.999x |
| ubuntu-24.04-native | snapshot | kiwipete | chess | 0.999x |
| ubuntu-24.04-native | snapshot | middlegame | cozy | 0.999x |
| ubuntu-24.04-native | snapshot | promotion | chess | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3750 | ferrum | 7167 | 1.911x |
| ubuntu-24.04-arm-native | 6199 | shakmaty | 7936 | 1.280x |
| ubuntu-24.04-native | 5754 | shakmaty | 6564 | 1.141x |
| ubuntu-24.04-pext | 5648 | shakmaty | 7392 | 1.309x |
| ubuntu-24.04-portable | 6389 | shakmaty | 8443 | 1.321x |
| windows-2025-native | 20900 | shakmaty | 23200 | 1.110x |

Cold wins: 6/6 (separate from native cases).
