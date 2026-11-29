| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 76 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 85 | 85 | 11 | 87 |
| ubuntu-24.04-pext | 85 | 85 | 10 | 87 |
| ubuntu-24.04-portable | 81 | 79 | 12 | 87 |
| windows-2025-native | 80 | 74 | 13 | 87 |
| ALL | 488 | 478 | 70 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.982x | 1.262x | 34/36 | 0.930x |
| chess960_materialize | 0.981x | 1.448x | 12/12 | 1.104x |
| chess960_perft_d3 | 1.004x | 1.527x | 12/12 | 1.313x |
| corpus_count | 1.212x | 1.331x | 12/12 | 1.014x |
| corpus_materialize | 1.011x | 1.108x | 12/12 | 1.006x |
| corpus_uci_sorted | 1.019x | 1.490x | 12/12 | 1.235x |
| count | 1.022x | 1.528x | 36/36 | 1.006x |
| fen_parse | 1.032x | 1.252x | 36/36 | 1.094x |
| fen_write_native_ep | 0.969x | 1.753x | 36/36 | 1.405x |
| make_unmake_full | 0.985x | 1.288x | 36/36 | 1.016x |
| materialize | 0.976x | 1.438x | 35/36 | 0.975x |
| perft_bulk_d4 | 1.044x | 1.290x | 31/36 | 0.876x |
| perft_full_d3 | 1.174x | 1.586x | 36/36 | 1.144x |
| polyglot_key | 1.008x | 38.114x | 12/12 | 15.779x |
| polyglot_recompute | 1.525x | 1.571x | 12/12 | 1.264x |
| repetition_key | 1.047x | 24.273x | 12/12 | 13.786x |
| replay_checked_native | 0.994x | 1.136x | 12/12 | 1.016x |
| replay_trusted_native | 1.035x | 0.814x | 4/12 | 0.578x |
| san_parse_all | 1.034x | 1.810x | 36/36 | 1.383x |
| san_render_native | 0.986x | 2.576x | 36/36 | 1.879x |
| snapshot | 0.955x | 1.014x | 19/36 | 0.704x |
| startpos | 1.005x | 1.185x | 5/6 | 0.995x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.578x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.606x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.687x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.693x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.699x |
| macos-15-native | snapshot | tactical | chess | 0.704x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.711x |
| macos-15-native | snapshot | start | ferrum | 0.775x |
| macos-15-native | snapshot | endgame | ferrum | 0.786x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.789x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.817x |
| windows-2025-native | snapshot | tactical | ferrum | 0.847x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.876x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.910x |
| macos-15-native | apply_children_full | kiwipete | shakmaty | 0.930x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.934x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.936x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.936x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.937x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.938x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.941x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.956x |
| macos-15-native | materialize | middlegame | ultra | 0.975x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.975x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.992x |
| ubuntu-24.04-portable | perft_bulk_d4 | promotion | ultra | 0.992x |
| windows-2025-native | startpos | start | shakmaty | 0.995x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.997x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.998x |
| macos-15-native | apply_children_full | tactical | chess | 0.998x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.999x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.999x |
| windows-2025-native | snapshot | middlegame | chess | 0.999x |
| windows-2025-native | snapshot | start | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4833 | shakmaty | 6541 | 1.353x |
| ubuntu-24.04-arm-native | 7144 | shakmaty | 8680 | 1.215x |
| ubuntu-24.04-native | 7173 | shakmaty | 8407 | 1.172x |
| ubuntu-24.04-pext | 5594 | shakmaty | 6706 | 1.199x |
| ubuntu-24.04-portable | 5996 | shakmaty | 6871 | 1.146x |
| windows-2025-native | 19900 | shakmaty | 23300 | 1.171x |

Cold wins: 6/6 (separate from native cases).
