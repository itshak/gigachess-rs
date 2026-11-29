| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 74 | 13 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 84 | 78 | 14 | 87 |
| ubuntu-24.04-pext | 85 | 85 | 16 | 87 |
| ubuntu-24.04-portable | 85 | 79 | 12 | 87 |
| windows-2025-native | 83 | 78 | 14 | 87 |
| ALL | 494 | 473 | 81 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.969x | 1.251x | 34/36 | 0.887x |
| chess960_materialize | 1.023x | 1.534x | 12/12 | 1.273x |
| chess960_perft_d3 | 0.982x | 1.544x | 12/12 | 1.353x |
| corpus_count | 1.152x | 1.383x | 12/12 | 1.011x |
| corpus_materialize | 0.990x | 1.149x | 12/12 | 1.052x |
| corpus_uci_sorted | 1.037x | 1.475x | 12/12 | 1.276x |
| count | 1.064x | 1.532x | 35/36 | 0.963x |
| fen_parse | 0.977x | 1.198x | 36/36 | 1.042x |
| fen_write_native_ep | 1.004x | 1.831x | 36/36 | 1.427x |
| make_unmake_full | 0.938x | 1.251x | 35/36 | 0.991x |
| materialize | 1.025x | 1.424x | 36/36 | 1.042x |
| perft_bulk_d4 | 1.049x | 1.316x | 33/36 | 0.911x |
| perft_full_d3 | 1.193x | 1.580x | 36/36 | 1.060x |
| polyglot_key | 0.978x | 34.851x | 12/12 | 17.006x |
| polyglot_recompute | 1.446x | 1.491x | 12/12 | 1.197x |
| repetition_key | 0.990x | 21.668x | 12/12 | 15.070x |
| replay_checked_native | 1.017x | 1.152x | 12/12 | 1.019x |
| replay_trusted_native | 1.041x | 0.800x | 4/12 | 0.584x |
| san_parse_all | 1.005x | 1.878x | 36/36 | 1.435x |
| san_render_native | 1.009x | 2.575x | 36/36 | 1.876x |
| snapshot | 0.988x | 1.014x | 24/36 | 0.897x |
| startpos | 1.000x | 1.215x | 5/6 | 1.000x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.584x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.597x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.678x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.679x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.696x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.723x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.727x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.754x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.887x |
| macos-15-native | snapshot | middlegame | cozy | 0.897x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.911x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.934x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.938x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.940x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.944x |
| macos-15-native | count | middlegame | cozy | 0.963x |
| windows-2025-native | perft_bulk_d4 | kiwipete | ultra | 0.971x |
| macos-15-native | apply_children_full | tactical | shakmaty | 0.972x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.979x |
| windows-2025-native | snapshot | kiwipete | cozy | 0.984x |
| windows-2025-native | snapshot | tactical | cozy | 0.985x |
| macos-15-native | snapshot | start | ferrum | 0.986x |
| macos-15-native | make_unmake_full | promotion | ultra | 0.991x |
| macos-15-native | snapshot | tactical | cozy | 0.992x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 1.000x |
| ubuntu-24.04-native | startpos | start | shakmaty | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6666 | shakmaty | 9291 | 1.394x |
| ubuntu-24.04-arm-native | 5360 | shakmaty | 7848 | 1.464x |
| ubuntu-24.04-native | 6706 | shakmaty | 9733 | 1.451x |
| ubuntu-24.04-pext | 5889 | shakmaty | 6850 | 1.163x |
| ubuntu-24.04-portable | 6696 | shakmaty | 6921 | 1.034x |
| windows-2025-native | 13800 | shakmaty | 21500 | 1.558x |

Cold wins: 6/6 (separate from native cases).
