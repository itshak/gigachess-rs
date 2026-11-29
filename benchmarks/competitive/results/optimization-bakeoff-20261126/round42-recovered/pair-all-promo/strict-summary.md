| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 79 | 77 | 13 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 83 | 83 | 14 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 13 | 87 |
| ubuntu-24.04-portable | 79 | 78 | 12 | 87 |
| windows-2025-native | 84 | 83 | 12 | 87 |
| ALL | 488 | 483 | 76 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.982x | 1.241x | 35/36 | 0.952x |
| chess960_materialize | 0.993x | 1.475x | 12/12 | 1.306x |
| chess960_perft_d3 | 1.012x | 1.524x | 12/12 | 1.324x |
| corpus_count | 1.142x | 1.366x | 12/12 | 1.037x |
| corpus_materialize | 1.037x | 1.176x | 12/12 | 1.070x |
| corpus_uci_sorted | 0.995x | 1.558x | 12/12 | 1.402x |
| count | 1.021x | 1.524x | 36/36 | 1.066x |
| fen_parse | 1.029x | 1.172x | 33/36 | 0.948x |
| fen_write_native_ep | 1.008x | 1.713x | 36/36 | 1.426x |
| make_unmake_full | 0.972x | 1.269x | 36/36 | 1.025x |
| materialize | 1.019x | 1.320x | 34/36 | 0.804x |
| perft_bulk_d4 | 1.068x | 1.328x | 33/36 | 0.888x |
| perft_full_d3 | 1.168x | 1.514x | 36/36 | 1.285x |
| polyglot_key | 1.025x | 32.985x | 12/12 | 16.996x |
| polyglot_recompute | 1.426x | 1.438x | 12/12 | 1.151x |
| repetition_key | 1.024x | 22.524x | 12/12 | 14.813x |
| replay_checked_native | 0.964x | 1.121x | 12/12 | 1.038x |
| replay_trusted_native | 0.931x | 0.734x | 3/12 | 0.525x |
| san_parse_all | 1.011x | 1.881x | 36/36 | 1.380x |
| san_render_native | 1.003x | 2.640x | 36/36 | 1.763x |
| snapshot | 0.988x | 1.062x | 21/36 | 0.932x |
| startpos | 1.007x | 1.197x | 5/6 | 0.998x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.525x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.549x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.570x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.585x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.618x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.622x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.633x |
| macos-15-native | materialize | tactical | ultra | 0.804x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.881x |
| windows-2025-native | perft_bulk_d4 | promotion | ultra | 0.888x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | cozy | 0.932x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.938x |
| ubuntu-24.04-arm-native | snapshot | start | chess | 0.943x |
| ubuntu-24.04-native | fen_parse | kiwipete | ultra | 0.948x |
| ubuntu-24.04-portable | materialize | promotion | ultra | 0.950x |
| ubuntu-24.04-arm-native | snapshot | endgame | cozy | 0.950x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.952x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.955x |
| macos-15-native | snapshot | start | ferrum | 0.958x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.958x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.960x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.961x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.968x |
| macos-15-native | snapshot | endgame | ferrum | 0.968x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.970x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.970x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.976x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.978x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.985x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.990x |
| macos-15-native | snapshot | tactical | ferrum | 0.992x |
| ubuntu-24.04-native | fen_parse | promotion | ultra | 0.996x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.997x |
| windows-2025-native | startpos | start | shakmaty | 0.998x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 4416 | chess | 7167 | 1.623x |
| ubuntu-24.04-arm-native | 6672 | shakmaty | 8319 | 1.247x |
| ubuntu-24.04-native | 8706 | shakmaty | 11261 | 1.293x |
| ubuntu-24.04-pext | 6276 | shakmaty | 6522 | 1.039x |
| ubuntu-24.04-portable | 8135 | shakmaty | 10831 | 1.331x |
| windows-2025-native | 18300 | shakmaty | 22500 | 1.230x |

Cold wins: 6/6 (separate from native cases).
