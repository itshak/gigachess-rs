| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 76 | 74 | 13 | 87 |
| ubuntu-24.04-arm-native | 84 | 77 | 12 | 87 |
| ubuntu-24.04-native | 81 | 77 | 13 | 87 |
| ubuntu-24.04-pext | 80 | 78 | 12 | 87 |
| ubuntu-24.04-portable | 80 | 78 | 11 | 87 |
| windows-2025-native | 81 | 78 | 12 | 87 |
| ALL | 482 | 462 | 73 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.983x | 1.255x | 34/36 | 0.919x |
| chess960_materialize | 0.980x | 1.463x | 12/12 | 1.270x |
| chess960_perft_d3 | 1.001x | 1.519x | 12/12 | 1.380x |
| corpus_count | 1.073x | 1.409x | 12/12 | 1.053x |
| corpus_materialize | 0.997x | 1.199x | 12/12 | 1.128x |
| corpus_uci_sorted | 1.006x | 1.590x | 12/12 | 1.421x |
| count | 1.031x | 1.506x | 36/36 | 1.114x |
| fen_parse | 0.987x | 1.208x | 35/36 | 0.998x |
| fen_write_native_ep | 1.010x | 1.710x | 36/36 | 1.423x |
| make_unmake_full | 0.955x | 1.266x | 35/36 | 0.998x |
| materialize | 1.003x | 1.236x | 35/36 | 0.988x |
| perft_bulk_d4 | 1.053x | 1.399x | 36/36 | 1.098x |
| perft_full_d3 | 1.073x | 1.347x | 35/36 | 0.981x |
| polyglot_key | 1.022x | 26.607x | 12/12 | 16.999x |
| polyglot_recompute | 1.286x | 1.324x | 12/12 | 1.131x |
| repetition_key | 1.035x | 20.752x | 12/12 | 15.871x |
| replay_checked_native | 0.943x | 1.059x | 10/12 | 0.972x |
| replay_trusted_native | 0.900x | 0.798x | 3/12 | 0.545x |
| san_parse_all | 0.975x | 1.892x | 36/36 | 1.469x |
| san_render_native | 1.043x | 2.594x | 36/36 | 1.605x |
| snapshot | 0.837x | 0.987x | 13/36 | 0.907x |
| startpos | 0.891x | 1.146x | 6/6 | 1.036x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.545x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.563x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.579x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.643x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.668x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.714x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.881x |
| macos-15-native | snapshot | endgame | ferrum | 0.907x |
| windows-2025-native | snapshot | endgame | ferrum | 0.914x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.919x |
| ubuntu-24.04-portable | snapshot | middlegame | chess | 0.928x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.936x |
| ubuntu-24.04-portable | snapshot | start | chess | 0.940x |
| ubuntu-24.04-portable | snapshot | promotion | chess | 0.942x |
| ubuntu-24.04-portable | snapshot | endgame | chess | 0.942x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.963x |
| macos-15-native | snapshot | tactical | ferrum | 0.969x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.972x |
| ubuntu-24.04-portable | snapshot | kiwipete | chess | 0.973x |
| macos-15-native | perft_full_d3 | start | ultra | 0.981x |
| macos-15-native | snapshot | start | ferrum | 0.982x |
| macos-15-native | materialize | kiwipete | ultra | 0.988x |
| macos-15-native | snapshot | promotion | ferrum | 0.990x |
| windows-2025-native | replay_checked_native | seeded | cozy | 0.991x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.994x |
| ubuntu-24.04-pext | snapshot | tactical | ferrum | 0.995x |
| ubuntu-24.04-pext | snapshot | start | ferrum | 0.996x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.997x |
| ubuntu-24.04-pext | snapshot | kiwipete | ferrum | 0.997x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.998x |
| macos-15-native | fen_parse | tactical | shakmaty | 0.998x |
| ubuntu-24.04-pext | snapshot | middlegame | ferrum | 0.998x |
| ubuntu-24.04-native | snapshot | middlegame | ferrum | 0.999x |
| windows-2025-native | snapshot | start | ferrum | 0.999x |
| ubuntu-24.04-pext | snapshot | promotion | ferrum | 0.999x |
| ubuntu-24.04-native | snapshot | promotion | ferrum | 1.000x |
| ubuntu-24.04-native | snapshot | start | ferrum | 1.000x |
| windows-2025-native | snapshot | promotion | ferrum | 1.000x |
| windows-2025-native | snapshot | middlegame | ferrum | 1.000x |
| ubuntu-24.04-native | snapshot | tactical | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4000 | shakmaty | 5708 | 1.427x |
| ubuntu-24.04-arm-native | 5847 | shakmaty | 6919 | 1.183x |
| ubuntu-24.04-native | 6330 | shakmaty | 7962 | 1.258x |
| ubuntu-24.04-pext | 9086 | shakmaty | 10590 | 1.166x |
| ubuntu-24.04-portable | 8536 | shakmaty | 9738 | 1.141x |
| windows-2025-native | 18100 | shakmaty | 22800 | 1.260x |

Cold wins: 6/6 (separate from native cases).
