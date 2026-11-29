| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 80 | 78 | 15 | 87 |
| ubuntu-24.04-arm-native | 79 | 78 | 12 | 87 |
| ubuntu-24.04-native | 82 | 81 | 11 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 13 | 87 |
| ubuntu-24.04-portable | 79 | 76 | 11 | 87 |
| windows-2025-native | 80 | 77 | 13 | 87 |
| ALL | 485 | 474 | 75 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.986x | 1.264x | 36/36 | 1.023x |
| chess960_materialize | 0.977x | 1.436x | 12/12 | 1.254x |
| chess960_perft_d3 | 0.985x | 1.504x | 12/12 | 1.395x |
| corpus_count | 1.102x | 1.408x | 11/12 | 0.890x |
| corpus_materialize | 1.026x | 1.191x | 12/12 | 1.093x |
| corpus_uci_sorted | 1.004x | 1.599x | 12/12 | 1.324x |
| count | 1.018x | 1.484x | 36/36 | 1.008x |
| fen_parse | 1.005x | 1.166x | 34/36 | 0.884x |
| fen_write_native_ep | 0.996x | 1.706x | 36/36 | 1.373x |
| make_unmake_full | 0.942x | 1.274x | 35/36 | 0.979x |
| materialize | 1.013x | 1.265x | 35/36 | 0.967x |
| perft_bulk_d4 | 1.029x | 1.371x | 36/36 | 1.048x |
| perft_full_d3 | 1.060x | 1.390x | 36/36 | 1.148x |
| polyglot_key | 1.044x | 30.534x | 12/12 | 16.793x |
| polyglot_recompute | 1.329x | 1.390x | 12/12 | 1.119x |
| repetition_key | 0.999x | 20.641x | 12/12 | 14.801x |
| replay_checked_native | 0.940x | 1.082x | 11/12 | 0.979x |
| replay_trusted_native | 0.940x | 0.719x | 2/12 | 0.467x |
| san_parse_all | 0.972x | 1.830x | 36/36 | 1.326x |
| san_render_native | 0.999x | 2.585x | 36/36 | 1.746x |
| snapshot | 1.006x | 1.074x | 16/36 | 0.649x |
| startpos | 0.923x | 1.136x | 5/6 | 0.906x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.467x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.540x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.567x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.574x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.626x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.648x |
| macos-15-native | snapshot | middlegame | ferrum | 0.649x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.657x |
| macos-15-native | snapshot | start | ferrum | 0.769x |
| windows-2025-native | fen_parse | tactical | ultra | 0.884x |
| ubuntu-24.04-native | corpus_count | lichess300 | ultra | 0.890x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.898x |
| ubuntu-24.04-native | startpos | start | shakmaty | 0.906x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.907x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.926x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.935x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.950x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.964x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.965x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.966x |
| macos-15-native | materialize | kiwipete | ultra | 0.967x |
| macos-15-native | snapshot | tactical | ferrum | 0.968x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.971x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.979x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.979x |
| windows-2025-native | snapshot | middlegame | cozy | 0.982x |
| windows-2025-native | snapshot | tactical | ferrum | 0.988x |
| windows-2025-native | snapshot | start | ferrum | 0.995x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.995x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.998x |
| windows-2025-native | snapshot | endgame | chess | 0.998x |
| macos-15-native | snapshot | promotion | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 5750 | shakmaty | 8417 | 1.464x |
| ubuntu-24.04-arm-native | 5664 | shakmaty | 8504 | 1.501x |
| ubuntu-24.04-native | 5779 | shakmaty | 7902 | 1.367x |
| ubuntu-24.04-pext | 7414 | shakmaty | 10920 | 1.473x |
| ubuntu-24.04-portable | 8806 | shakmaty | 9167 | 1.041x |
| windows-2025-native | 18800 | shakmaty | 29500 | 1.569x |

Cold wins: 6/6 (separate from native cases).
