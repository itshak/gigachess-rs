| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 74 | 72 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 82 | 80 | 13 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 11 | 87 |
| ubuntu-24.04-portable | 81 | 77 | 13 | 87 |
| windows-2025-native | 79 | 76 | 12 | 87 |
| ALL | 479 | 467 | 73 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.971x | 1.254x | 33/36 | 0.944x |
| chess960_materialize | 1.010x | 1.446x | 12/12 | 1.264x |
| chess960_perft_d3 | 0.982x | 1.482x | 12/12 | 1.314x |
| corpus_count | 1.136x | 1.364x | 11/12 | 0.942x |
| corpus_materialize | 1.014x | 1.136x | 11/12 | 0.898x |
| corpus_uci_sorted | 1.006x | 1.532x | 12/12 | 1.125x |
| count | 1.042x | 1.527x | 36/36 | 1.073x |
| fen_parse | 1.024x | 1.150x | 33/36 | 0.967x |
| fen_write_native_ep | 0.990x | 1.703x | 36/36 | 1.079x |
| make_unmake_full | 0.968x | 1.280x | 36/36 | 1.017x |
| materialize | 1.007x | 1.365x | 33/36 | 0.749x |
| perft_bulk_d4 | 1.045x | 1.363x | 35/36 | 0.986x |
| perft_full_d3 | 1.153x | 1.520x | 36/36 | 1.237x |
| polyglot_key | 1.054x | 33.648x | 12/12 | 17.087x |
| polyglot_recompute | 1.470x | 1.470x | 12/12 | 1.180x |
| repetition_key | 1.036x | 20.789x | 12/12 | 15.028x |
| replay_checked_native | 0.968x | 1.076x | 9/12 | 0.925x |
| replay_trusted_native | 0.951x | 0.728x | 2/12 | 0.548x |
| san_parse_all | 0.996x | 1.889x | 36/36 | 1.187x |
| san_render_native | 1.004x | 2.589x | 36/36 | 1.813x |
| snapshot | 1.007x | 1.033x | 18/36 | 0.653x |
| startpos | 0.999x | 1.253x | 6/6 | 1.120x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.548x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.560x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.599x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.617x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.620x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.622x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.640x |
| macos-15-native | snapshot | start | ferrum | 0.653x |
| macos-15-native | snapshot | middlegame | ferrum | 0.700x |
| macos-15-native | materialize | kiwipete | ultra | 0.749x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.794x |
| macos-15-native | corpus_materialize | seeded | ultra | 0.898x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.925x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.934x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.935x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.938x |
| windows-2025-native | replay_checked_native | lichess300 | cozy | 0.939x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.940x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.940x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.942x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.943x |
| macos-15-native | apply_children_full | middlegame | cozy | 0.944x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.947x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.948x |
| macos-15-native | snapshot | promotion | ferrum | 0.951x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.955x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.967x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.971x |
| macos-15-native | materialize | tactical | ultra | 0.976x |
| macos-15-native | materialize | middlegame | ultra | 0.977x |
| windows-2025-native | fen_parse | tactical | shakmaty | 0.984x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.986x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.988x |
| windows-2025-native | snapshot | middlegame | chess | 0.989x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.991x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.994x |
| ubuntu-24.04-native | replay_trusted_native | seeded | shakmaty | 0.995x |
| windows-2025-native | snapshot | promotion | cozy | 0.997x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.998x |
| windows-2025-native | snapshot | tactical | cozy | 0.998x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.999x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6583 | shakmaty | 6083 | 0.924x |
| ubuntu-24.04-arm-native | 6816 | shakmaty | 8936 | 1.311x |
| ubuntu-24.04-native | 7594 | shakmaty | 11021 | 1.451x |
| ubuntu-24.04-pext | 6107 | shakmaty | 8179 | 1.339x |
| ubuntu-24.04-portable | 5423 | ferrum | 8193 | 1.511x |
| windows-2025-native | 17600 | shakmaty | 22800 | 1.295x |

Cold wins: 5/6 (separate from native cases).
