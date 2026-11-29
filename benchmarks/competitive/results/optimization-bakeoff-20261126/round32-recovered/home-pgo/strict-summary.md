| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 83 | 78 | 12 | 87 |
| ubuntu-24.04-arm-native | 84 | 84 | 13 | 87 |
| ubuntu-24.04-native | 78 | 77 | 11 | 87 |
| ubuntu-24.04-pext | 86 | 86 | 19 | 87 |
| ubuntu-24.04-portable | 84 | 82 | 18 | 87 |
| windows-2025-native | 77 | 76 | 12 | 87 |
| ALL | 492 | 483 | 85 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.052x | 1.463x | 35/36 | 0.972x |
| chess960_materialize | 1.034x | 1.384x | 12/12 | 1.223x |
| chess960_perft_d3 | 1.139x | 1.491x | 12/12 | 1.393x |
| corpus_count | 1.003x | 1.270x | 10/12 | 0.854x |
| corpus_materialize | 1.081x | 1.177x | 12/12 | 1.011x |
| corpus_uci_sorted | 1.046x | 1.594x | 12/12 | 1.443x |
| count | 1.014x | 1.430x | 34/36 | 0.880x |
| fen_parse | 1.089x | 1.320x | 36/36 | 1.094x |
| fen_write_native_ep | 0.980x | 1.649x | 36/36 | 1.294x |
| make_unmake_full | 1.074x | 1.283x | 35/36 | 0.898x |
| materialize | 1.033x | 1.216x | 35/36 | 0.928x |
| perft_bulk_d4 | 1.043x | 1.274x | 35/36 | 0.930x |
| perft_full_d3 | 1.104x | 1.537x | 36/36 | 1.200x |
| polyglot_key | 0.986x | 32.757x | 12/12 | 16.013x |
| polyglot_recompute | 1.026x | 1.572x | 12/12 | 1.257x |
| repetition_key | 0.845x | 20.065x | 12/12 | 14.364x |
| replay_checked_native | 1.004x | 1.102x | 12/12 | 1.002x |
| replay_trusted_native | 1.061x | 0.793x | 5/12 | 0.494x |
| san_parse_all | 1.134x | 1.982x | 36/36 | 1.345x |
| san_render_native | 1.095x | 2.695x | 36/36 | 1.796x |
| snapshot | 0.715x | 0.850x | 22/36 | 0.424x |
| startpos | 0.996x | 1.299x | 5/6 | 1.000x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| windows-2025-native | snapshot | promotion | ferrum | 0.424x |
| windows-2025-native | snapshot | endgame | ferrum | 0.425x |
| windows-2025-native | snapshot | start | ferrum | 0.428x |
| windows-2025-native | snapshot | kiwipete | ferrum | 0.431x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.462x |
| windows-2025-native | snapshot | tactical | ferrum | 0.467x |
| ubuntu-24.04-native | snapshot | middlegame | ferrum | 0.490x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.494x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.522x |
| ubuntu-24.04-native | snapshot | kiwipete | ferrum | 0.531x |
| ubuntu-24.04-native | snapshot | endgame | ferrum | 0.537x |
| ubuntu-24.04-native | snapshot | promotion | ferrum | 0.541x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.552x |
| ubuntu-24.04-native | snapshot | tactical | ferrum | 0.580x |
| ubuntu-24.04-native | snapshot | start | ferrum | 0.585x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.631x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.656x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.671x |
| ubuntu-24.04-native | corpus_count | lichess300 | ultra | 0.854x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.876x |
| ubuntu-24.04-portable | count | middlegame | ferrum | 0.880x |
| windows-2025-native | make_unmake_full | promotion | ultra | 0.898x |
| ubuntu-24.04-portable | count | promotion | ferrum | 0.915x |
| macos-15-native | materialize | kiwipete | ultra | 0.928x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.930x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.932x |
| ubuntu-24.04-arm-native | apply_children_full | tactical | shakmaty | 0.972x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.980x |
| macos-15-native | snapshot | start | ferrum | 0.988x |
| windows-2025-native | startpos | start | shakmaty | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5500 | ferrum | 5917 | 1.076x |
| ubuntu-24.04-arm-native | 4864 | shakmaty | 7832 | 1.610x |
| ubuntu-24.04-native | 7341 | shakmaty | 6830 | 0.930x |
| ubuntu-24.04-pext | 9939 | shakmaty | 10119 | 1.018x |
| ubuntu-24.04-portable | 8055 | shakmaty | 6780 | 0.842x |
| windows-2025-native | 7800 | shakmaty | 13700 | 1.756x |

Cold wins: 4/6 (separate from native cases).
