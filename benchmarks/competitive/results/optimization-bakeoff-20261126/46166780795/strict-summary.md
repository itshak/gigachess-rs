| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 76 | 73 | 14 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 81 | 74 | 18 | 87 |
| ubuntu-24.04-pext | 83 | 79 | 18 | 87 |
| ubuntu-24.04-portable | 86 | 80 | 14 | 87 |
| windows-2025-native | 82 | 80 | 13 | 87 |
| ALL | 487 | 465 | 89 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.994x | 1.255x | 35/36 | 0.982x |
| chess960_materialize | 1.004x | 1.459x | 12/12 | 1.277x |
| chess960_perft_d3 | 1.029x | 1.529x | 12/12 | 1.194x |
| corpus_count | 1.134x | 1.430x | 12/12 | 1.107x |
| corpus_materialize | 1.043x | 1.165x | 12/12 | 1.041x |
| corpus_uci_sorted | 0.997x | 1.489x | 12/12 | 1.174x |
| count | 1.053x | 1.560x | 36/36 | 1.078x |
| fen_parse | 1.009x | 1.179x | 35/36 | 0.960x |
| fen_write_native_ep | 0.996x | 1.772x | 36/36 | 1.412x |
| make_unmake_full | 0.980x | 1.302x | 35/36 | 0.971x |
| materialize | 1.006x | 1.346x | 32/36 | 0.858x |
| perft_bulk_d4 | 1.060x | 1.339x | 34/36 | 0.956x |
| perft_full_d3 | 1.200x | 1.572x | 36/36 | 1.185x |
| polyglot_key | 1.000x | 32.123x | 12/12 | 15.948x |
| polyglot_recompute | 1.442x | 1.469x | 12/12 | 1.147x |
| repetition_key | 1.022x | 20.589x | 12/12 | 13.957x |
| replay_checked_native | 0.991x | 1.134x | 12/12 | 1.033x |
| replay_trusted_native | 1.034x | 0.797x | 4/12 | 0.532x |
| san_parse_all | 1.026x | 1.937x | 36/36 | 1.398x |
| san_render_native | 1.062x | 2.639x | 36/36 | 1.808x |
| snapshot | 1.005x | 0.988x | 19/36 | 0.886x |
| startpos | 1.003x | 1.221x | 5/6 | 0.996x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.532x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.579x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.676x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.682x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.699x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.715x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.726x |
| macos-15-native | materialize | middlegame | ultra | 0.858x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.876x |
| macos-15-native | snapshot | promotion | ferrum | 0.886x |
| macos-15-native | materialize | tactical | ultra | 0.887x |
| macos-15-native | snapshot | tactical | ferrum | 0.902x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | middlegame | cozy | 0.945x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.950x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.956x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.960x |
| macos-15-native | materialize | kiwipete | ultra | 0.963x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.966x |
| macos-15-native | make_unmake_full | promotion | ultra | 0.971x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.982x |
| windows-2025-native | snapshot | endgame | chess | 0.985x |
| macos-15-native | materialize | promotion | ultra | 0.985x |
| windows-2025-native | snapshot | middlegame | chess | 0.987x |
| windows-2025-native | snapshot | promotion | ferrum | 0.990x |
| ubuntu-24.04-pext | snapshot | middlegame | cozy | 0.990x |
| ubuntu-24.04-native | snapshot | tactical | cozy | 0.991x |
| macos-15-native | snapshot | start | ferrum | 0.995x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.996x |
| windows-2025-native | snapshot | start | chess | 0.996x |
| ubuntu-24.04-native | snapshot | kiwipete | chess | 0.996x |
| ubuntu-24.04-pext | snapshot | endgame | chess | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6208 | shakmaty | 10250 | 1.651x |
| ubuntu-24.04-arm-native | 7072 | chess | 10160 | 1.437x |
| ubuntu-24.04-native | 6706 | chess | 8382 | 1.250x |
| ubuntu-24.04-pext | 5549 | shakmaty | 5921 | 1.067x |
| ubuntu-24.04-portable | 9247 | shakmaty | 12263 | 1.326x |
| windows-2025-native | 16000 | shakmaty | 25200 | 1.575x |

Cold wins: 6/6 (separate from native cases).
