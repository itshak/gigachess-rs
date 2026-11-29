| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 77 | 74 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 84 | 15 | 87 |
| ubuntu-24.04-pext | 82 | 81 | 15 | 87 |
| ubuntu-24.04-portable | 87 | 85 | 15 | 87 |
| windows-2025-native | 85 | 84 | 12 | 87 |
| ALL | 495 | 487 | 81 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.952x | 1.210x | 34/36 | 0.848x |
| chess960_materialize | 1.010x | 1.513x | 12/12 | 1.318x |
| chess960_perft_d3 | 1.013x | 1.534x | 12/12 | 1.384x |
| corpus_count | 1.132x | 1.331x | 11/12 | 0.955x |
| corpus_materialize | 1.042x | 1.180x | 12/12 | 1.032x |
| corpus_uci_sorted | 1.020x | 1.512x | 12/12 | 1.311x |
| count | 1.031x | 1.534x | 36/36 | 1.206x |
| fen_parse | 0.993x | 1.193x | 31/36 | 0.918x |
| fen_write_native_ep | 0.996x | 1.768x | 36/36 | 1.425x |
| make_unmake_full | 0.967x | 1.263x | 36/36 | 1.029x |
| materialize | 1.010x | 1.325x | 35/36 | 0.971x |
| perft_bulk_d4 | 1.042x | 1.331x | 33/36 | 0.910x |
| perft_full_d3 | 1.196x | 1.574x | 36/36 | 1.243x |
| polyglot_key | 1.009x | 29.554x | 12/12 | 16.445x |
| polyglot_recompute | 1.441x | 1.423x | 12/12 | 1.142x |
| repetition_key | 0.996x | 20.866x | 12/12 | 13.957x |
| replay_checked_native | 1.028x | 1.165x | 12/12 | 1.023x |
| replay_trusted_native | 1.035x | 0.855x | 6/12 | 0.535x |
| san_parse_all | 1.016x | 1.943x | 36/36 | 1.361x |
| san_render_native | 1.015x | 2.652x | 36/36 | 1.697x |
| snapshot | 1.120x | 1.112x | 27/36 | 0.935x |
| startpos | 0.999x | 1.180x | 6/6 | 1.002x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.535x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.595x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.655x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.684x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.710x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.817x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.848x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.910x |
| ubuntu-24.04-pext | fen_parse | start | ultra | 0.918x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.935x |
| macos-15-native | snapshot | start | cozy | 0.939x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.946x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.950x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.950x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.955x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.955x |
| macos-15-native | materialize | middlegame | ultra | 0.971x |
| macos-15-native | snapshot | middlegame | ferrum | 0.977x |
| ubuntu-24.04-pext | fen_parse | tactical | ultra | 0.979x |
| ubuntu-24.04-pext | fen_parse | middlegame | ultra | 0.990x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.990x |
| ubuntu-24.04-pext | fen_parse | promotion | ultra | 0.992x |
| ubuntu-24.04-pext | fen_parse | endgame | ultra | 0.995x |
| macos-15-native | apply_children_full | kiwipete | shakmaty | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 7500 | chess | 8500 | 1.133x |
| ubuntu-24.04-arm-native | 6527 | chess | 8511 | 1.304x |
| ubuntu-24.04-native | 6986 | shakmaty | 7867 | 1.126x |
| ubuntu-24.04-pext | 6139 | shakmaty | 7962 | 1.297x |
| ubuntu-24.04-portable | 7341 | shakmaty | 9985 | 1.360x |
| windows-2025-native | 20000 | shakmaty | 24300 | 1.215x |

Cold wins: 6/6 (separate from native cases).
