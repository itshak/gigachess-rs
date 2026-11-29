| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 82 | 77 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 78 | 12 | 87 |
| ubuntu-24.04-native | 82 | 81 | 13 | 87 |
| ubuntu-24.04-pext | 81 | 79 | 15 | 87 |
| ubuntu-24.04-portable | 83 | 79 | 12 | 87 |
| windows-2025-native | 81 | 79 | 13 | 87 |
| ALL | 488 | 473 | 77 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.010x | 1.287x | 36/36 | 1.054x |
| chess960_materialize | 1.002x | 1.471x | 12/12 | 1.250x |
| chess960_perft_d3 | 0.994x | 1.507x | 12/12 | 1.332x |
| corpus_count | 1.114x | 1.363x | 12/12 | 1.076x |
| corpus_materialize | 1.033x | 1.156x | 12/12 | 1.053x |
| corpus_uci_sorted | 1.018x | 1.516x | 12/12 | 1.393x |
| count | 1.044x | 1.536x | 36/36 | 1.070x |
| fen_parse | 1.033x | 1.144x | 29/36 | 0.960x |
| fen_write_native_ep | 1.006x | 1.745x | 36/36 | 1.258x |
| make_unmake_full | 0.982x | 1.291x | 36/36 | 1.050x |
| materialize | 0.986x | 1.348x | 36/36 | 1.010x |
| perft_bulk_d4 | 1.056x | 1.350x | 35/36 | 0.967x |
| perft_full_d3 | 1.167x | 1.543x | 36/36 | 1.189x |
| polyglot_key | 1.028x | 32.265x | 12/12 | 16.211x |
| polyglot_recompute | 1.477x | 1.464x | 12/12 | 1.181x |
| repetition_key | 1.002x | 20.460x | 12/12 | 14.564x |
| replay_checked_native | 0.976x | 1.107x | 10/12 | 0.967x |
| replay_trusted_native | 0.959x | 0.746x | 4/12 | 0.514x |
| san_parse_all | 1.017x | 1.907x | 36/36 | 1.301x |
| san_render_native | 1.002x | 2.595x | 36/36 | 1.778x |
| snapshot | 0.994x | 1.037x | 20/36 | 0.814x |
| startpos | 1.017x | 1.233x | 6/6 | 1.111x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.514x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.549x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.588x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.593x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.598x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.614x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.704x |
| windows-2025-native | snapshot | start | ferrum | 0.814x |
| windows-2025-native | snapshot | endgame | cozy | 0.829x |
| windows-2025-native | snapshot | middlegame | cozy | 0.843x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.927x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | chess | 0.938x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.941x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.950x |
| ubuntu-24.04-arm-native | snapshot | promotion | chess | 0.950x |
| macos-15-native | snapshot | middlegame | ferrum | 0.957x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.960x |
| ubuntu-24.04-pext | fen_parse | endgame | ultra | 0.965x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.967x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.967x |
| ubuntu-24.04-pext | fen_parse | start | ultra | 0.970x |
| macos-15-native | snapshot | promotion | ferrum | 0.979x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.981x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.990x |
| ubuntu-24.04-native | fen_parse | promotion | ultra | 0.993x |
| ubuntu-24.04-pext | fen_parse | promotion | ultra | 0.994x |
| ubuntu-24.04-pext | fen_parse | kiwipete | ultra | 0.995x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.997x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.998x |
| macos-15-native | snapshot | tactical | ferrum | 0.998x |
| windows-2025-native | snapshot | tactical | chess | 1.000x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3125 | shakmaty | 5042 | 1.613x |
| ubuntu-24.04-arm-native | 7543 | shakmaty | 10239 | 1.357x |
| ubuntu-24.04-native | 8736 | ferrum | 13335 | 1.526x |
| ubuntu-24.04-pext | 6067 | shakmaty | 7322 | 1.207x |
| ubuntu-24.04-portable | 5640 | shakmaty | 6361 | 1.128x |
| windows-2025-native | 24300 | shakmaty | 22100 | 0.909x |

Cold wins: 5/6 (separate from native cases).
