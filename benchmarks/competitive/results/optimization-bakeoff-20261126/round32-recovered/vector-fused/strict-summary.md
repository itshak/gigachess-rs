| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 77 | 73 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 77 | 12 | 87 |
| ubuntu-24.04-native | 83 | 80 | 15 | 87 |
| ubuntu-24.04-pext | 79 | 75 | 16 | 87 |
| ubuntu-24.04-portable | 75 | 68 | 14 | 87 |
| windows-2025-native | 81 | 77 | 12 | 87 |
| ALL | 474 | 450 | 81 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.851x | 1.099x | 32/36 | 0.862x |
| chess960_materialize | 0.974x | 1.481x | 12/12 | 1.278x |
| chess960_perft_d3 | 0.976x | 1.532x | 12/12 | 1.336x |
| corpus_count | 1.132x | 1.366x | 11/12 | 0.859x |
| corpus_materialize | 0.964x | 1.121x | 11/12 | 0.945x |
| corpus_uci_sorted | 0.941x | 1.429x | 12/12 | 1.144x |
| count | 1.040x | 1.541x | 36/36 | 1.072x |
| fen_parse | 0.961x | 1.176x | 36/36 | 1.040x |
| fen_write_native_ep | 0.973x | 1.789x | 36/36 | 1.181x |
| make_unmake_full | 0.872x | 1.152x | 30/36 | 0.956x |
| materialize | 0.991x | 1.411x | 33/36 | 0.915x |
| perft_bulk_d4 | 1.045x | 1.324x | 34/36 | 0.944x |
| perft_full_d3 | 1.166x | 1.569x | 36/36 | 1.290x |
| polyglot_key | 1.021x | 35.611x | 12/12 | 16.566x |
| polyglot_recompute | 1.422x | 1.502x | 12/12 | 1.012x |
| repetition_key | 0.947x | 20.128x | 12/12 | 14.355x |
| replay_checked_native | 0.891x | 1.050x | 11/12 | 0.964x |
| replay_trusted_native | 0.862x | 0.690x | 2/12 | 0.497x |
| san_parse_all | 0.997x | 1.862x | 36/36 | 1.333x |
| san_render_native | 0.996x | 2.591x | 36/36 | 1.922x |
| snapshot | 1.010x | 1.013x | 16/36 | 0.932x |
| startpos | 1.008x | 1.269x | 6/6 | 1.120x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.497x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.516x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.588x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.593x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.597x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.605x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.621x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.657x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.840x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.859x |
| ubuntu-24.04-portable | apply_children_full | promotion | chess | 0.862x |
| ubuntu-24.04-portable | apply_children_full | tactical | chess | 0.884x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.905x |
| macos-15-native | materialize | middlegame | ultra | 0.915x |
| macos-15-native | materialize | kiwipete | ultra | 0.922x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.932x |
| macos-15-native | snapshot | tactical | ferrum | 0.938x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.943x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.944x |
| macos-15-native | corpus_materialize | seeded | ultra | 0.945x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.948x |
| windows-2025-native | snapshot | tactical | cozy | 0.953x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.954x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.954x |
| macos-15-native | snapshot | promotion | ferrum | 0.955x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.955x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.955x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.956x |
| ubuntu-24.04-portable | apply_children_full | kiwipete | chess | 0.958x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.964x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.968x |
| ubuntu-24.04-pext | make_unmake_full | promotion | ultra | 0.972x |
| ubuntu-24.04-portable | make_unmake_full | promotion | ultra | 0.972x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.974x |
| macos-15-native | materialize | tactical | ultra | 0.983x |
| windows-2025-native | snapshot | start | ferrum | 0.987x |
| ubuntu-24.04-pext | snapshot | promotion | cozy | 0.991x |
| ubuntu-24.04-pext | snapshot | middlegame | chess | 0.992x |
| ubuntu-24.04-portable | make_unmake_full | tactical | ultra | 0.993x |
| ubuntu-24.04-pext | snapshot | tactical | cozy | 0.994x |
| windows-2025-native | snapshot | endgame | chess | 0.994x |
| ubuntu-24.04-pext | snapshot | kiwipete | cozy | 0.999x |
| ubuntu-24.04-portable | apply_children_full | middlegame | chess | 0.999x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.999x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 1.000x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 1.000x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2833 | shakmaty | 8000 | 2.824x |
| ubuntu-24.04-arm-native | 6616 | shakmaty | 8088 | 1.222x |
| ubuntu-24.04-native | 6067 | shakmaty | 8450 | 1.393x |
| ubuntu-24.04-pext | 5514 | shakmaty | 7240 | 1.313x |
| ubuntu-24.04-portable | 5311 | shakmaty | 6120 | 1.152x |
| windows-2025-native | 17500 | shakmaty | 26800 | 1.531x |

Cold wins: 6/6 (separate from native cases).
