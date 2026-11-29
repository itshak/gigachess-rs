| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 75 | 75 | 13 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 77 | 77 | 9 | 87 |
| ubuntu-24.04-pext | 77 | 76 | 11 | 87 |
| ubuntu-24.04-portable | 85 | 82 | 11 | 87 |
| windows-2025-native | 78 | 76 | 12 | 87 |
| ALL | 470 | 464 | 68 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.985x | 1.316x | 35/36 | 0.846x |
| chess960_materialize | 0.944x | 1.456x | 12/12 | 1.196x |
| chess960_perft_d3 | 0.926x | 1.428x | 12/12 | 1.072x |
| corpus_count | 1.139x | 1.351x | 12/12 | 1.052x |
| corpus_materialize | 1.037x | 1.159x | 12/12 | 1.047x |
| corpus_uci_sorted | 1.009x | 1.528x | 12/12 | 1.260x |
| count | 0.979x | 1.464x | 36/36 | 1.100x |
| fen_parse | 0.955x | 1.169x | 34/36 | 0.959x |
| fen_write_native_ep | 0.949x | 1.665x | 36/36 | 1.306x |
| make_unmake_full | 0.956x | 1.254x | 34/36 | 0.976x |
| materialize | 0.991x | 1.317x | 32/36 | 0.833x |
| perft_bulk_d4 | 1.020x | 1.331x | 33/36 | 0.916x |
| perft_full_d3 | 1.030x | 1.396x | 36/36 | 1.052x |
| polyglot_key | 1.002x | 30.378x | 12/12 | 17.054x |
| polyglot_recompute | 1.355x | 1.363x | 12/12 | 1.071x |
| repetition_key | 1.049x | 20.497x | 12/12 | 15.817x |
| replay_checked_native | 0.938x | 1.078x | 9/12 | 0.973x |
| replay_trusted_native | 0.971x | 0.778x | 3/12 | 0.523x |
| san_parse_all | 0.981x | 1.815x | 36/36 | 1.462x |
| san_render_native | 1.001x | 2.573x | 36/36 | 1.761x |
| snapshot | 0.847x | 0.949x | 11/36 | 0.734x |
| startpos | 0.928x | 1.116x | 3/6 | 0.874x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.523x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.564x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.637x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.645x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.651x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.668x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.699x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.734x |
| ubuntu-24.04-pext | snapshot | kiwipete | chess | 0.744x |
| ubuntu-24.04-pext | snapshot | tactical | chess | 0.744x |
| ubuntu-24.04-pext | snapshot | promotion | chess | 0.752x |
| ubuntu-24.04-pext | snapshot | start | chess | 0.753x |
| ubuntu-24.04-pext | snapshot | endgame | chess | 0.775x |
| macos-15-native | materialize | kiwipete | ultra | 0.833x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.846x |
| macos-15-native | materialize | middlegame | ultra | 0.847x |
| windows-2025-native | startpos | start | shakmaty | 0.874x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.916x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.919x |
| ubuntu-24.04-native | snapshot | tactical | chess | 0.927x |
| ubuntu-24.04-native | snapshot | endgame | cozy | 0.928x |
| ubuntu-24.04-native | snapshot | kiwipete | chess | 0.933x |
| ubuntu-24.04-native | snapshot | promotion | cozy | 0.933x |
| ubuntu-24.04-native | snapshot | middlegame | cozy | 0.937x |
| ubuntu-24.04-native | snapshot | start | cozy | 0.938x |
| macos-15-native | materialize | tactical | ultra | 0.939x |
| ubuntu-24.04-arm-native | snapshot | tactical | chess | 0.946x |
| ubuntu-24.04-arm-native | snapshot | endgame | chess | 0.956x |
| macos-15-native | snapshot | middlegame | ferrum | 0.956x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.957x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.958x |
| macos-15-native | fen_parse | promotion | cozy | 0.959x |
| macos-15-native | snapshot | start | ferrum | 0.960x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | chess | 0.960x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.966x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.973x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.975x |
| ubuntu-24.04-arm-native | snapshot | promotion | chess | 0.975x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.976x |
| macos-15-native | make_unmake_full | tactical | ultra | 0.976x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.982x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.984x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.987x |
| macos-15-native | fen_parse | middlegame | cozy | 0.993x |
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.994x |
| ubuntu-24.04-arm-native | startpos | start | shakmaty | 0.996x |
| windows-2025-native | snapshot | endgame | ferrum | 0.996x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.998x |
| windows-2025-native | snapshot | tactical | ferrum | 0.998x |
| windows-2025-native | materialize | kiwipete | ultra | 0.999x |
| windows-2025-native | snapshot | promotion | ferrum | 0.999x |
| windows-2025-native | snapshot | middlegame | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4208 | shakmaty | 8000 | 1.901x |
| ubuntu-24.04-arm-native | 4639 | shakmaty | 8664 | 1.868x |
| ubuntu-24.04-native | 6725 | shakmaty | 7669 | 1.140x |
| ubuntu-24.04-pext | 7048 | shakmaty | 10318 | 1.464x |
| ubuntu-24.04-portable | 7574 | shakmaty | 9608 | 1.269x |
| windows-2025-native | 11700 | shakmaty | 17300 | 1.479x |

Cold wins: 6/6 (separate from native cases).
