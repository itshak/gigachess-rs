| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 80 | 78 | 13 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 84 | 15 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 13 | 87 |
| ubuntu-24.04-portable | 82 | 78 | 10 | 87 |
| windows-2025-native | 82 | 80 | 12 | 87 |
| ALL | 493 | 483 | 75 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.023x | 1.282x | 36/36 | 1.061x |
| chess960_materialize | 0.975x | 1.459x | 12/12 | 1.190x |
| chess960_perft_d3 | 0.951x | 1.506x | 12/12 | 1.339x |
| corpus_count | 1.086x | 1.347x | 11/12 | 0.981x |
| corpus_materialize | 0.986x | 1.154x | 12/12 | 1.022x |
| corpus_uci_sorted | 0.995x | 1.477x | 12/12 | 1.295x |
| count | 1.044x | 1.529x | 36/36 | 1.153x |
| fen_parse | 0.997x | 1.182x | 36/36 | 1.040x |
| fen_write_native_ep | 1.006x | 1.723x | 36/36 | 1.318x |
| make_unmake_full | 0.993x | 1.298x | 36/36 | 1.018x |
| materialize | 1.022x | 1.364x | 35/36 | 0.786x |
| perft_bulk_d4 | 1.066x | 1.302x | 33/36 | 0.733x |
| perft_full_d3 | 1.210x | 1.587x | 36/36 | 1.074x |
| polyglot_key | 0.930x | 32.890x | 12/12 | 16.543x |
| polyglot_recompute | 1.443x | 1.516x | 12/12 | 1.225x |
| repetition_key | 0.938x | 20.160x | 12/12 | 14.283x |
| replay_checked_native | 1.006x | 1.197x | 12/12 | 1.055x |
| replay_trusted_native | 0.974x | 0.754x | 3/12 | 0.499x |
| san_parse_all | 1.040x | 1.879x | 36/36 | 1.309x |
| san_render_native | 1.016x | 2.612x | 36/36 | 1.867x |
| snapshot | 1.021x | 1.031x | 21/36 | 0.787x |
| startpos | 1.058x | 1.254x | 6/6 | 1.116x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.499x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.547x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.574x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.603x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.665x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.678x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.694x |
| macos-15-native | perft_bulk_d4 | start | ultra | 0.733x |
| macos-15-native | materialize | kiwipete | ultra | 0.786x |
| macos-15-native | snapshot | tactical | ferrum | 0.787x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.871x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.924x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.924x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | chess | 0.929x |
| ubuntu-24.04-arm-native | snapshot | tactical | cozy | 0.935x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.950x |
| windows-2025-native | snapshot | promotion | chess | 0.953x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.954x |
| macos-15-native | snapshot | middlegame | ferrum | 0.955x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.958x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.968x |
| macos-15-native | snapshot | promotion | ferrum | 0.974x |
| ubuntu-24.04-portable | corpus_count | lichess300 | ultra | 0.981x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.982x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.983x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.991x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.996x |
| windows-2025-native | snapshot | endgame | cozy | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 10209 | shakmaty | 12417 | 1.216x |
| ubuntu-24.04-arm-native | 6047 | chess | 8584 | 1.420x |
| ubuntu-24.04-native | 6239 | shakmaty | 7718 | 1.237x |
| ubuntu-24.04-pext | 6264 | shakmaty | 7079 | 1.130x |
| ubuntu-24.04-portable | 8413 | shakmaty | 9244 | 1.099x |
| windows-2025-native | 18300 | shakmaty | 27100 | 1.481x |

Cold wins: 6/6 (separate from native cases).
