| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 82 | 80 | 10 | 87 |
| ubuntu-24.04-pext | 83 | 81 | 9 | 87 |
| ubuntu-24.04-portable | 82 | 77 | 12 | 87 |
| windows-2025-native | 83 | 82 | 13 | 87 |
| ALL | 487 | 475 | 68 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.989x | 1.210x | 35/36 | 0.949x |
| chess960_materialize | 0.958x | 1.466x | 12/12 | 1.245x |
| chess960_perft_d3 | 1.010x | 1.505x | 12/12 | 1.317x |
| corpus_count | 1.057x | 1.301x | 10/12 | 0.909x |
| corpus_materialize | 0.996x | 1.130x | 11/12 | 0.970x |
| corpus_uci_sorted | 0.995x | 1.539x | 12/12 | 1.257x |
| count | 1.038x | 1.527x | 36/36 | 1.106x |
| fen_parse | 1.014x | 1.181x | 34/36 | 0.945x |
| fen_write_native_ep | 0.997x | 1.655x | 36/36 | 1.335x |
| make_unmake_full | 0.939x | 1.221x | 34/36 | 0.939x |
| materialize | 0.982x | 1.277x | 34/36 | 0.941x |
| perft_bulk_d4 | 1.058x | 1.345x | 35/36 | 0.963x |
| perft_full_d3 | 1.173x | 1.503x | 36/36 | 1.072x |
| polyglot_key | 0.987x | 31.805x | 12/12 | 15.712x |
| polyglot_recompute | 1.457x | 1.503x | 12/12 | 1.165x |
| repetition_key | 1.008x | 22.324x | 12/12 | 14.196x |
| replay_checked_native | 0.947x | 1.124x | 12/12 | 1.025x |
| replay_trusted_native | 0.890x | 0.688x | 2/12 | 0.440x |
| san_parse_all | 0.992x | 1.828x | 36/36 | 1.380x |
| san_render_native | 0.994x | 2.617x | 36/36 | 1.779x |
| snapshot | 1.006x | 1.172x | 24/36 | 0.835x |
| startpos | 0.978x | 1.166x | 4/6 | 0.994x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.440x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.469x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.544x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.548x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.609x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.613x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.630x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.771x |
| macos-15-native | snapshot | start | cozy | 0.835x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.908x |
| ubuntu-24.04-native | corpus_count | lichess300 | ultra | 0.909x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.921x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.928x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.931x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.937x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.939x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.939x |
| macos-15-native | snapshot | middlegame | ferrum | 0.940x |
| macos-15-native | materialize | tactical | ultra | 0.941x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.944x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.945x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.949x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.959x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.963x |
| macos-15-native | corpus_materialize | lichess300 | ultra | 0.970x |
| macos-15-native | snapshot | endgame | ferrum | 0.972x |
| ubuntu-24.04-pext | make_unmake_full | promotion | ultra | 0.979x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.982x |
| windows-2025-native | startpos | start | shakmaty | 0.994x |
| ubuntu-24.04-portable | snapshot | start | chess | 0.996x |
| ubuntu-24.04-portable | snapshot | endgame | chess | 0.997x |
| macos-15-native | materialize | middlegame | ultra | 0.997x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.997x |
| ubuntu-24.04-portable | snapshot | middlegame | chess | 0.998x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.998x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 7167 | chess | 11542 | 1.610x |
| ubuntu-24.04-arm-native | 5769 | shakmaty | 8992 | 1.559x |
| ubuntu-24.04-native | 5849 | shakmaty | 6790 | 1.161x |
| ubuntu-24.04-pext | 4980 | shakmaty | 8455 | 1.698x |
| ubuntu-24.04-portable | 8816 | shakmaty | 10029 | 1.138x |
| windows-2025-native | 9000 | shakmaty | 12000 | 1.333x |

Cold wins: 6/6 (separate from native cases).
