| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 75 | 11 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 85 | 14 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 18 | 87 |
| ubuntu-24.04-portable | 83 | 79 | 17 | 87 |
| windows-2025-native | 85 | 84 | 12 | 87 |
| ALL | 496 | 486 | 84 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.009x | 1.275x | 36/36 | 1.023x |
| chess960_materialize | 1.025x | 1.508x | 12/12 | 1.245x |
| chess960_perft_d3 | 1.029x | 1.507x | 12/12 | 1.355x |
| corpus_count | 1.139x | 1.337x | 11/12 | 0.907x |
| corpus_materialize | 1.028x | 1.152x | 12/12 | 1.054x |
| corpus_uci_sorted | 1.007x | 1.496x | 12/12 | 1.263x |
| count | 1.053x | 1.533x | 36/36 | 1.078x |
| fen_parse | 0.998x | 1.161x | 35/36 | 0.873x |
| fen_write_native_ep | 1.010x | 1.801x | 36/36 | 1.420x |
| make_unmake_full | 1.006x | 1.273x | 36/36 | 1.027x |
| materialize | 1.028x | 1.407x | 33/36 | 0.937x |
| perft_bulk_d4 | 1.059x | 1.343x | 33/36 | 0.946x |
| perft_full_d3 | 1.190x | 1.584x | 36/36 | 1.277x |
| polyglot_key | 1.023x | 36.348x | 12/12 | 16.693x |
| polyglot_recompute | 1.586x | 1.585x | 12/12 | 1.241x |
| repetition_key | 1.032x | 21.973x | 12/12 | 14.733x |
| replay_checked_native | 1.015x | 1.196x | 12/12 | 1.074x |
| replay_trusted_native | 0.993x | 0.780x | 4/12 | 0.529x |
| san_parse_all | 1.026x | 1.868x | 36/36 | 1.391x |
| san_render_native | 1.022x | 2.610x | 36/36 | 1.886x |
| snapshot | 1.025x | 1.136x | 26/36 | 0.933x |
| startpos | 1.044x | 1.191x | 6/6 | 1.009x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.529x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.543x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.575x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.685x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.700x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.715x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.742x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.804x |
| macos-15-native | fen_parse | kiwipete | ultra | 0.873x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.907x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.933x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.936x |
| macos-15-native | materialize | kiwipete | ultra | 0.937x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.942x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.946x |
| macos-15-native | materialize | middlegame | ultra | 0.950x |
| macos-15-native | materialize | tactical | ultra | 0.960x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.973x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.992x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.994x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.995x |
| macos-15-native | snapshot | promotion | ferrum | 0.997x |
| macos-15-native | snapshot | middlegame | ferrum | 0.997x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5584 | chess | 7208 | 1.291x |
| ubuntu-24.04-arm-native | 7184 | shakmaty | 8432 | 1.174x |
| ubuntu-24.04-native | 5545 | shakmaty | 5789 | 1.044x |
| ubuntu-24.04-pext | 4545 | shakmaty | 8645 | 1.902x |
| ubuntu-24.04-portable | 6356 | shakmaty | 8463 | 1.331x |
| windows-2025-native | 13100 | shakmaty | 17500 | 1.336x |

Cold wins: 6/6 (separate from native cases).
