| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 75 | 72 | 13 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 83 | 79 | 15 | 87 |
| ubuntu-24.04-pext | 82 | 81 | 11 | 87 |
| ubuntu-24.04-portable | 80 | 73 | 12 | 87 |
| windows-2025-native | 83 | 79 | 11 | 87 |
| ALL | 481 | 462 | 74 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.906x | 1.125x | 34/36 | 0.967x |
| chess960_materialize | 0.997x | 1.479x | 12/12 | 1.307x |
| chess960_perft_d3 | 1.008x | 1.522x | 12/12 | 1.319x |
| corpus_count | 1.140x | 1.306x | 12/12 | 1.008x |
| corpus_materialize | 1.005x | 1.099x | 11/12 | 0.901x |
| corpus_uci_sorted | 0.996x | 1.483x | 12/12 | 1.059x |
| count | 1.048x | 1.568x | 36/36 | 1.075x |
| fen_parse | 1.003x | 1.177x | 36/36 | 1.030x |
| fen_write_native_ep | 1.022x | 1.813x | 36/36 | 1.427x |
| make_unmake_full | 0.928x | 1.180x | 35/36 | 0.993x |
| materialize | 1.022x | 1.436x | 34/36 | 0.902x |
| perft_bulk_d4 | 1.072x | 1.277x | 33/36 | 0.916x |
| perft_full_d3 | 1.171x | 1.557x | 36/36 | 1.213x |
| polyglot_key | 1.005x | 37.295x | 12/12 | 16.551x |
| polyglot_recompute | 1.526x | 1.547x | 12/12 | 1.173x |
| repetition_key | 1.094x | 22.706x | 12/12 | 14.586x |
| replay_checked_native | 0.912x | 1.052x | 9/12 | 0.961x |
| replay_trusted_native | 0.844x | 0.675x | 0/12 | 0.497x |
| san_parse_all | 0.989x | 1.790x | 35/36 | 0.893x |
| san_render_native | 1.003x | 2.575x | 36/36 | 1.864x |
| snapshot | 1.018x | 1.044x | 21/36 | 0.747x |
| startpos | 0.991x | 1.188x | 5/6 | 0.993x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.497x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.523x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.532x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.571x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.587x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.592x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.606x |
| macos-15-native | snapshot | middlegame | cozy | 0.747x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.753x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.817x |
| macos-15-native | san_parse_all | kiwipete | shakmaty | 0.893x |
| macos-15-native | corpus_materialize | seeded | ferrum | 0.901x |
| macos-15-native | materialize | kiwipete | ultra | 0.902x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.916x |
| macos-15-native | materialize | tactical | ultra | 0.921x |
| ubuntu-24.04-arm-native | snapshot | start | cozy | 0.936x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.941x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.944x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.949x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.951x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.951x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.953x |
| ubuntu-24.04-native | replay_trusted_native | seeded | shakmaty | 0.955x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.961x |
| ubuntu-24.04-portable | apply_children_full | promotion | chess | 0.967x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.976x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.978x |
| ubuntu-24.04-pext | replay_trusted_native | seeded | shakmaty | 0.981x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.981x |
| ubuntu-24.04-arm-native | replay_checked_native | lichess300 | cozy | 0.988x |
| ubuntu-24.04-portable | apply_children_full | tactical | chess | 0.989x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.990x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.992x |
| macos-15-native | snapshot | start | ferrum | 0.993x |
| windows-2025-native | startpos | start | shakmaty | 0.993x |
| macos-15-native | snapshot | endgame | ferrum | 0.993x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.993x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.993x |
| macos-15-native | snapshot | tactical | ferrum | 0.994x |
| macos-15-native | snapshot | promotion | ferrum | 0.996x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6250 | shakmaty | 11292 | 1.807x |
| ubuntu-24.04-arm-native | 6472 | shakmaty | 8161 | 1.261x |
| ubuntu-24.04-native | 6336 | shakmaty | 7296 | 1.152x |
| ubuntu-24.04-pext | 5997 | shakmaty | 6932 | 1.156x |
| ubuntu-24.04-portable | 5953 | shakmaty | 7101 | 1.193x |
| windows-2025-native | 18400 | shakmaty | 20500 | 1.114x |

Cold wins: 6/6 (separate from native cases).
