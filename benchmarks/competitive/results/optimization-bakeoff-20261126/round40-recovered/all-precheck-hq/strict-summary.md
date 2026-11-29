| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 77 | 12 | 87 |
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 82 | 82 | 13 | 87 |
| ubuntu-24.04-pext | 79 | 75 | 13 | 87 |
| ubuntu-24.04-portable | 78 | 75 | 10 | 87 |
| windows-2025-native | 84 | 81 | 12 | 87 |
| ALL | 479 | 468 | 72 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.891x | 1.107x | 30/36 | 0.847x |
| chess960_materialize | 0.989x | 1.463x | 12/12 | 1.223x |
| chess960_perft_d3 | 0.999x | 1.529x | 12/12 | 1.302x |
| corpus_count | 1.094x | 1.332x | 10/12 | 0.969x |
| corpus_materialize | 1.005x | 1.147x | 12/12 | 1.025x |
| corpus_uci_sorted | 1.012x | 1.537x | 12/12 | 1.378x |
| count | 1.046x | 1.536x | 36/36 | 1.099x |
| fen_parse | 1.064x | 1.239x | 36/36 | 1.009x |
| fen_write_native_ep | 0.999x | 1.661x | 36/36 | 1.153x |
| make_unmake_full | 0.895x | 1.192x | 32/36 | 0.900x |
| materialize | 0.990x | 1.279x | 34/36 | 0.957x |
| perft_bulk_d4 | 1.065x | 1.338x | 35/36 | 0.956x |
| perft_full_d3 | 1.175x | 1.545x | 36/36 | 1.177x |
| polyglot_key | 0.992x | 32.878x | 12/12 | 16.361x |
| polyglot_recompute | 1.450x | 1.472x | 12/12 | 1.239x |
| repetition_key | 1.052x | 21.986x | 12/12 | 14.015x |
| replay_checked_native | 0.925x | 1.082x | 8/12 | 0.936x |
| replay_trusted_native | 0.874x | 0.646x | 1/12 | 0.424x |
| san_parse_all | 1.003x | 1.837x | 36/36 | 1.374x |
| san_render_native | 0.993x | 2.614x | 36/36 | 1.712x |
| snapshot | 1.013x | 1.127x | 24/36 | 0.942x |
| startpos | 0.983x | 1.190x | 5/6 | 0.991x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.424x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.430x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.515x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.529x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.554x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.570x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.590x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.774x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.839x |
| ubuntu-24.04-portable | apply_children_full | promotion | chess | 0.847x |
| ubuntu-24.04-portable | make_unmake_full | promotion | ultra | 0.900x |
| ubuntu-24.04-pext | make_unmake_full | promotion | ultra | 0.915x |
| ubuntu-24.04-native | replay_trusted_native | seeded | shakmaty | 0.917x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.936x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.942x |
| ubuntu-24.04-pext | make_unmake_full | tactical | ultra | 0.944x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.948x |
| ubuntu-24.04-pext | replay_trusted_native | seeded | shakmaty | 0.949x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.950x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.954x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.955x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.956x |
| macos-15-native | materialize | tactical | ultra | 0.957x |
| ubuntu-24.04-pext | apply_children_full | promotion | chess | 0.965x |
| ubuntu-24.04-portable | corpus_count | lichess300 | ultra | 0.969x |
| macos-15-native | materialize | kiwipete | ultra | 0.974x |
| macos-15-native | snapshot | endgame | ferrum | 0.975x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.975x |
| ubuntu-24.04-pext | replay_checked_native | lichess300 | cozy | 0.977x |
| ubuntu-24.04-arm-native | replay_checked_native | lichess300 | cozy | 0.979x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.979x |
| ubuntu-24.04-pext | make_unmake_full | middlegame | ultra | 0.982x |
| macos-15-native | snapshot | tactical | ferrum | 0.983x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.984x |
| ubuntu-24.04-native | replay_checked_native | seeded | cozy | 0.987x |
| ubuntu-24.04-portable | apply_children_full | endgame | chess | 0.987x |
| macos-15-native | apply_children_full | kiwipete | chess | 0.990x |
| windows-2025-native | startpos | start | shakmaty | 0.991x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.993x |
| ubuntu-24.04-portable | apply_children_full | tactical | ferrum | 0.994x |
| macos-15-native | snapshot | middlegame | ferrum | 0.998x |
| ubuntu-24.04-native | apply_children_full | promotion | cozy | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2791 | shakmaty | 4792 | 1.717x |
| ubuntu-24.04-arm-native | 5584 | shakmaty | 8711 | 1.560x |
| ubuntu-24.04-native | 8576 | shakmaty | 10189 | 1.188x |
| ubuntu-24.04-pext | 6074 | shakmaty | 8250 | 1.358x |
| ubuntu-24.04-portable | 7231 | shakmaty | 8613 | 1.191x |
| windows-2025-native | 16700 | shakmaty | 22500 | 1.347x |

Cold wins: 6/6 (separate from native cases).
