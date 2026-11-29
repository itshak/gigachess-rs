| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 74 | 13 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 84 | 14 | 87 |
| ubuntu-24.04-pext | 84 | 83 | 11 | 87 |
| ubuntu-24.04-portable | 84 | 78 | 12 | 87 |
| windows-2025-native | 83 | 79 | 15 | 87 |
| ALL | 493 | 477 | 77 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.025x | 1.278x | 36/36 | 1.009x |
| chess960_materialize | 0.963x | 1.450x | 12/12 | 1.252x |
| chess960_perft_d3 | 0.959x | 1.518x | 12/12 | 1.353x |
| corpus_count | 1.059x | 1.368x | 12/12 | 1.060x |
| corpus_materialize | 0.971x | 1.160x | 12/12 | 1.011x |
| corpus_uci_sorted | 0.995x | 1.500x | 12/12 | 1.303x |
| count | 1.035x | 1.550x | 36/36 | 1.074x |
| fen_parse | 1.085x | 1.245x | 36/36 | 1.100x |
| fen_write_native_ep | 1.002x | 1.749x | 36/36 | 1.297x |
| make_unmake_full | 0.993x | 1.278x | 35/36 | 0.995x |
| materialize | 1.018x | 1.339x | 32/36 | 0.810x |
| perft_bulk_d4 | 1.071x | 1.361x | 34/36 | 0.921x |
| perft_full_d3 | 1.181x | 1.525x | 36/36 | 1.227x |
| polyglot_key | 0.991x | 31.145x | 12/12 | 16.522x |
| polyglot_recompute | 1.412x | 1.473x | 12/12 | 1.174x |
| repetition_key | 0.960x | 20.592x | 12/12 | 15.164x |
| replay_checked_native | 0.927x | 1.115x | 11/12 | 0.993x |
| replay_trusted_native | 0.940x | 0.788x | 5/12 | 0.490x |
| san_parse_all | 1.023x | 1.938x | 36/36 | 1.390x |
| san_render_native | 1.003x | 2.533x | 36/36 | 1.619x |
| snapshot | 1.040x | 1.077x | 23/36 | 0.857x |
| startpos | 0.910x | 1.177x | 5/6 | 0.993x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.490x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.555x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.582x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.598x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.603x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.677x |
| macos-15-native | materialize | kiwipete | ultra | 0.810x |
| macos-15-native | snapshot | tactical | ferrum | 0.857x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.889x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | cozy | 0.898x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.921x |
| ubuntu-24.04-arm-native | snapshot | tactical | chess | 0.935x |
| ubuntu-24.04-arm-native | snapshot | start | cozy | 0.935x |
| ubuntu-24.04-arm-native | snapshot | endgame | chess | 0.939x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.945x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.950x |
| macos-15-native | materialize | tactical | ultra | 0.964x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.967x |
| macos-15-native | snapshot | promotion | ferrum | 0.980x |
| macos-15-native | materialize | middlegame | ultra | 0.984x |
| ubuntu-24.04-native | materialize | kiwipete | ultra | 0.992x |
| windows-2025-native | snapshot | endgame | cozy | 0.992x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.993x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.993x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.995x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.997x |
| windows-2025-native | snapshot | promotion | ferrum | 0.998x |
| macos-15-native | snapshot | start | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2958 | shakmaty | 6500 | 2.197x |
| ubuntu-24.04-arm-native | 6325 | shakmaty | 8228 | 1.301x |
| ubuntu-24.04-native | 6399 | shakmaty | 8803 | 1.376x |
| ubuntu-24.04-pext | 8193 | shakmaty | 9580 | 1.169x |
| ubuntu-24.04-portable | 5564 | shakmaty | 8032 | 1.444x |
| windows-2025-native | 15200 | shakmaty | 21000 | 1.382x |

Cold wins: 6/6 (separate from native cases).
