| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 77 | 74 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 78 | 12 | 87 |
| ubuntu-24.04-native | 83 | 82 | 10 | 87 |
| ubuntu-24.04-pext | 82 | 75 | 15 | 87 |
| ubuntu-24.04-portable | 81 | 78 | 13 | 87 |
| windows-2025-native | 85 | 83 | 12 | 87 |
| ALL | 487 | 470 | 74 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.925x | 1.188x | 35/36 | 0.892x |
| chess960_materialize | 0.991x | 1.482x | 12/12 | 1.247x |
| chess960_perft_d3 | 1.007x | 1.526x | 12/12 | 1.333x |
| corpus_count | 1.107x | 1.337x | 11/12 | 0.999x |
| corpus_materialize | 1.014x | 1.165x | 12/12 | 1.030x |
| corpus_uci_sorted | 0.999x | 1.514x | 12/12 | 1.313x |
| count | 1.040x | 1.553x | 36/36 | 1.159x |
| fen_parse | 0.959x | 1.173x | 35/36 | 0.986x |
| fen_write_native_ep | 1.010x | 1.754x | 36/36 | 1.392x |
| make_unmake_full | 0.938x | 1.228x | 32/36 | 0.968x |
| materialize | 1.007x | 1.334x | 34/36 | 0.904x |
| perft_bulk_d4 | 1.050x | 1.343x | 34/36 | 0.951x |
| perft_full_d3 | 1.183x | 1.566x | 36/36 | 1.259x |
| polyglot_key | 1.004x | 30.315x | 12/12 | 15.995x |
| polyglot_recompute | 1.434x | 1.444x | 12/12 | 1.124x |
| repetition_key | 1.034x | 20.079x | 12/12 | 14.186x |
| replay_checked_native | 0.989x | 1.146x | 11/12 | 1.000x |
| replay_trusted_native | 1.013x | 0.853x | 5/12 | 0.545x |
| san_parse_all | 1.008x | 1.887x | 36/36 | 1.523x |
| san_render_native | 0.984x | 2.479x | 36/36 | 1.570x |
| snapshot | 1.004x | 1.037x | 21/36 | 0.871x |
| startpos | 0.954x | 1.173x | 5/6 | 0.999x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.545x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.608x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.688x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.723x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.729x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.861x |
| macos-15-native | snapshot | start | ferrum | 0.871x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.892x |
| macos-15-native | materialize | tactical | ultra | 0.904x |
| macos-15-native | snapshot | endgame | ferrum | 0.905x |
| ubuntu-24.04-arm-native | snapshot | promotion | cozy | 0.926x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.943x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | cozy | 0.945x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.947x |
| macos-15-native | snapshot | tactical | ferrum | 0.950x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.951x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.952x |
| ubuntu-24.04-pext | perft_bulk_d4 | promotion | ultra | 0.957x |
| macos-15-native | make_unmake_full | promotion | ultra | 0.968x |
| macos-15-native | materialize | middlegame | ultra | 0.968x |
| ubuntu-24.04-pext | fen_parse | promotion | ferrum | 0.986x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.988x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.989x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.989x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.992x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.994x |
| ubuntu-24.04-pext | snapshot | endgame | chess | 0.994x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.995x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.996x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.998x |
| macos-15-native | corpus_count | lichess300 | ultra | 0.999x |
| ubuntu-24.04-pext | make_unmake_full | promotion | ultra | 0.999x |
| windows-2025-native | startpos | start | shakmaty | 0.999x |
| windows-2025-native | replay_checked_native | seeded | cozy | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 3750 | shakmaty | 6583 | 1.755x |
| ubuntu-24.04-arm-native | 6527 | chess | 8344 | 1.278x |
| ubuntu-24.04-native | 5279 | shakmaty | 7407 | 1.403x |
| ubuntu-24.04-pext | 5208 | shakmaty | 8281 | 1.590x |
| ubuntu-24.04-portable | 6229 | shakmaty | 7922 | 1.272x |
| windows-2025-native | 14700 | shakmaty | 22600 | 1.537x |

Cold wins: 6/6 (separate from native cases).
