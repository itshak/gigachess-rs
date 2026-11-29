| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 78 | 15 | 87 |
| ubuntu-24.04-arm-native | 78 | 77 | 12 | 87 |
| ubuntu-24.04-native | 84 | 84 | 9 | 87 |
| ubuntu-24.04-pext | 85 | 82 | 13 | 87 |
| ubuntu-24.04-portable | 81 | 78 | 12 | 87 |
| windows-2025-native | 81 | 79 | 12 | 87 |
| ALL | 488 | 478 | 73 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.956x | 1.227x | 34/36 | 0.941x |
| chess960_materialize | 0.980x | 1.460x | 12/12 | 1.320x |
| chess960_perft_d3 | 0.996x | 1.492x | 12/12 | 1.344x |
| corpus_count | 1.148x | 1.280x | 11/12 | 0.916x |
| corpus_materialize | 1.035x | 1.158x | 12/12 | 1.058x |
| corpus_uci_sorted | 1.023x | 1.550x | 12/12 | 1.278x |
| count | 1.034x | 1.546x | 36/36 | 1.074x |
| fen_parse | 1.013x | 1.194x | 36/36 | 1.039x |
| fen_write_native_ep | 0.986x | 1.742x | 36/36 | 1.331x |
| make_unmake_full | 0.953x | 1.241x | 34/36 | 0.914x |
| materialize | 0.983x | 1.353x | 34/36 | 0.935x |
| perft_bulk_d4 | 1.054x | 1.301x | 32/36 | 0.914x |
| perft_full_d3 | 1.164x | 1.578x | 36/36 | 1.327x |
| polyglot_key | 1.011x | 36.106x | 12/12 | 16.318x |
| polyglot_recompute | 1.522x | 1.549x | 12/12 | 1.267x |
| repetition_key | 0.994x | 22.835x | 12/12 | 14.071x |
| replay_checked_native | 0.946x | 1.112x | 12/12 | 1.007x |
| replay_trusted_native | 0.908x | 0.714x | 2/12 | 0.471x |
| san_parse_all | 0.984x | 1.760x | 36/36 | 1.385x |
| san_render_native | 0.989x | 2.610x | 36/36 | 1.806x |
| snapshot | 0.986x | 1.085x | 24/36 | 0.755x |
| startpos | 0.959x | 1.218x | 5/6 | 1.000x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.471x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.538x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.562x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.581x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.586x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.626x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.645x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.755x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.825x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.914x |
| windows-2025-native | make_unmake_full | promotion | ultra | 0.914x |
| ubuntu-24.04-native | corpus_count | lichess300 | ultra | 0.916x |
| windows-2025-native | snapshot | endgame | cozy | 0.926x |
| macos-15-native | materialize | kiwipete | ultra | 0.935x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.937x |
| macos-15-native | snapshot | endgame | ferrum | 0.937x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.950x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.952x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.953x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.967x |
| macos-15-native | materialize | tactical | ultra | 0.970x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.973x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.975x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.976x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.991x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.997x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.998x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.998x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.999x |
| windows-2025-native | startpos | start | shakmaty | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3917 | ferrum | 8125 | 2.074x |
| ubuntu-24.04-arm-native | 5784 | shakmaty | 8928 | 1.544x |
| ubuntu-24.04-native | 6650 | shakmaty | 10827 | 1.628x |
| ubuntu-24.04-pext | 5420 | shakmaty | 7154 | 1.320x |
| ubuntu-24.04-portable | 6922 | shakmaty | 8104 | 1.171x |
| windows-2025-native | 15500 | shakmaty | 20400 | 1.316x |

Cold wins: 6/6 (separate from native cases).
