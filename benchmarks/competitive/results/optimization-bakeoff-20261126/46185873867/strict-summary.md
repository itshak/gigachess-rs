| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 80 | 78 | 14 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 11 | 87 |
| ubuntu-24.04-native | 86 | 84 | 13 | 87 |
| ubuntu-24.04-pext | 84 | 84 | 14 | 87 |
| ubuntu-24.04-portable | 82 | 79 | 13 | 87 |
| windows-2025-native | 84 | 83 | 12 | 87 |
| ALL | 495 | 487 | 77 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.004x | 1.291x | 35/36 | 0.916x |
| chess960_materialize | 0.993x | 1.469x | 12/12 | 1.244x |
| chess960_perft_d3 | 1.001x | 1.526x | 12/12 | 1.374x |
| corpus_count | 1.143x | 1.334x | 11/12 | 0.900x |
| corpus_materialize | 1.020x | 1.152x | 12/12 | 1.051x |
| corpus_uci_sorted | 1.010x | 1.547x | 12/12 | 1.354x |
| count | 1.022x | 1.500x | 36/36 | 1.072x |
| fen_parse | 1.032x | 1.222x | 36/36 | 1.041x |
| fen_write_native_ep | 0.988x | 1.777x | 36/36 | 1.419x |
| make_unmake_full | 0.990x | 1.327x | 36/36 | 1.065x |
| materialize | 1.009x | 1.354x | 35/36 | 0.904x |
| perft_bulk_d4 | 1.037x | 1.330x | 34/36 | 0.929x |
| perft_full_d3 | 1.172x | 1.553x | 36/36 | 1.161x |
| polyglot_key | 1.004x | 33.714x | 12/12 | 16.354x |
| polyglot_recompute | 1.496x | 1.504x | 12/12 | 1.192x |
| repetition_key | 0.995x | 22.031x | 12/12 | 14.331x |
| replay_checked_native | 1.005x | 1.155x | 12/12 | 1.027x |
| replay_trusted_native | 1.032x | 0.773x | 4/12 | 0.493x |
| san_parse_all | 0.991x | 1.846x | 36/36 | 1.111x |
| san_render_native | 0.990x | 2.592x | 36/36 | 1.812x |
| snapshot | 1.040x | 1.133x | 23/36 | 0.705x |
| startpos | 1.044x | 1.178x | 5/6 | 0.998x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.493x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.530x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.582x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.668x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.691x |
| macos-15-native | snapshot | middlegame | ferrum | 0.705x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.714x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.715x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.773x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.900x |
| macos-15-native | materialize | kiwipete | ultra | 0.904x |
| windows-2025-native | snapshot | start | ferrum | 0.913x |
| macos-15-native | apply_children_full | tactical | chess | 0.916x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.929x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.953x |
| macos-15-native | snapshot | endgame | ferrum | 0.958x |
| macos-15-native | snapshot | start | ferrum | 0.981x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.991x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.994x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.995x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.997x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.998x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2625 | shakmaty | 4375 | 1.667x |
| ubuntu-24.04-arm-native | 6384 | shakmaty | 8776 | 1.375x |
| ubuntu-24.04-native | 7465 | shakmaty | 11041 | 1.479x |
| ubuntu-24.04-pext | 6782 | shakmaty | 8762 | 1.292x |
| ubuntu-24.04-portable | 5605 | shakmaty | 7591 | 1.354x |
| windows-2025-native | 9900 | shakmaty | 13200 | 1.333x |

Cold wins: 6/6 (separate from native cases).
