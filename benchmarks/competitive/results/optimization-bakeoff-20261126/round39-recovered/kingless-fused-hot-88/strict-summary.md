| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 75 | 74 | 12 | 87 |
| ubuntu-24.04-arm-native | 82 | 78 | 12 | 87 |
| ubuntu-24.04-native | 83 | 77 | 13 | 87 |
| ubuntu-24.04-pext | 80 | 78 | 14 | 87 |
| ubuntu-24.04-portable | 82 | 77 | 11 | 87 |
| windows-2025-native | 81 | 76 | 12 | 87 |
| ALL | 483 | 460 | 74 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.981x | 1.251x | 34/36 | 0.840x |
| chess960_materialize | 0.989x | 1.483x | 12/12 | 1.225x |
| chess960_perft_d3 | 1.021x | 1.531x | 12/12 | 1.371x |
| corpus_count | 1.141x | 1.374x | 11/12 | 0.976x |
| corpus_materialize | 1.017x | 1.174x | 12/12 | 1.064x |
| corpus_uci_sorted | 1.015x | 1.512x | 12/12 | 1.372x |
| count | 1.029x | 1.509x | 36/36 | 1.061x |
| fen_parse | 1.081x | 1.224x | 36/36 | 1.069x |
| fen_write_native_ep | 1.015x | 1.775x | 36/36 | 1.434x |
| make_unmake_full | 0.984x | 1.257x | 36/36 | 1.014x |
| materialize | 0.992x | 1.332x | 34/36 | 0.955x |
| perft_bulk_d4 | 1.084x | 1.359x | 34/36 | 0.942x |
| perft_full_d3 | 1.082x | 1.404x | 36/36 | 1.093x |
| polyglot_key | 1.039x | 32.530x | 12/12 | 17.194x |
| polyglot_recompute | 1.445x | 1.483x | 12/12 | 1.193x |
| repetition_key | 1.034x | 20.869x | 12/12 | 15.820x |
| replay_checked_native | 0.955x | 1.099x | 12/12 | 1.003x |
| replay_trusted_native | 0.916x | 0.749x | 2/12 | 0.528x |
| san_parse_all | 0.987x | 1.909x | 36/36 | 1.474x |
| san_render_native | 1.000x | 2.542x | 36/36 | 1.601x |
| snapshot | 0.921x | 0.980x | 15/36 | 0.734x |
| startpos | 0.734x | 0.978x | 5/6 | 0.424x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-pext | startpos | start | shakmaty | 0.424x |
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.528x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.548x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.549x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.609x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.627x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.642x |
| windows-2025-native | snapshot | middlegame | ferrum | 0.734x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.759x |
| macos-15-native | snapshot | middlegame | ferrum | 0.831x |
| windows-2025-native | apply_children_full | promotion | cozy | 0.840x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.840x |
| macos-15-native | snapshot | start | ferrum | 0.883x |
| macos-15-native | snapshot | tactical | ferrum | 0.940x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.942x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.949x |
| macos-15-native | materialize | kiwipete | ultra | 0.955x |
| windows-2025-native | replay_trusted_native | seeded | shakmaty | 0.971x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.972x |
| macos-15-native | snapshot | promotion | ferrum | 0.973x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.976x |
| ubuntu-24.04-arm-native | apply_children_full | promotion | ferrum | 0.980x |
| macos-15-native | materialize | tactical | ultra | 0.983x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.988x |
| macos-15-native | snapshot | endgame | ferrum | 0.989x |
| ubuntu-24.04-native | snapshot | middlegame | ferrum | 0.994x |
| ubuntu-24.04-native | snapshot | start | ferrum | 0.997x |
| windows-2025-native | snapshot | tactical | ferrum | 0.998x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.999x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.999x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.999x |
| ubuntu-24.04-pext | snapshot | kiwipete | ferrum | 0.999x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.999x |
| ubuntu-24.04-pext | snapshot | start | ferrum | 0.999x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.999x |
| ubuntu-24.04-pext | snapshot | middlegame | ferrum | 1.000x |
| windows-2025-native | snapshot | kiwipete | ferrum | 1.000x |
| ubuntu-24.04-pext | snapshot | tactical | ferrum | 1.000x |
| ubuntu-24.04-pext | snapshot | endgame | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 6458 | shakmaty | 11750 | 1.819x |
| ubuntu-24.04-arm-native | 6360 | shakmaty | 8265 | 1.300x |
| ubuntu-24.04-native | 6251 | shakmaty | 7942 | 1.271x |
| ubuntu-24.04-pext | 6430 | shakmaty | 7230 | 1.124x |
| ubuntu-24.04-portable | 6498 | shakmaty | 7744 | 1.192x |
| windows-2025-native | 16500 | shakmaty | 20200 | 1.224x |

Cold wins: 6/6 (separate from native cases).
