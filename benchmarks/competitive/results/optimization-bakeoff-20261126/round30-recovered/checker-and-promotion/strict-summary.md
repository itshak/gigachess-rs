| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 76 | 73 | 12 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 86 | 86 | 13 | 87 |
| ubuntu-24.04-pext | 85 | 85 | 10 | 87 |
| ubuntu-24.04-portable | 80 | 80 | 12 | 87 |
| windows-2025-native | 84 | 84 | 11 | 87 |
| ALL | 490 | 487 | 70 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 1.004x | 1.328x | 35/36 | 0.976x |
| chess960_materialize | 1.008x | 1.468x | 12/12 | 1.247x |
| chess960_perft_d3 | 1.006x | 1.536x | 12/12 | 1.428x |
| corpus_count | 1.089x | 1.343x | 10/12 | 0.908x |
| corpus_materialize | 0.987x | 1.169x | 12/12 | 1.071x |
| corpus_uci_sorted | 0.984x | 1.546x | 12/12 | 1.293x |
| count | 1.035x | 1.514x | 36/36 | 1.114x |
| fen_parse | 1.004x | 1.241x | 36/36 | 1.042x |
| fen_write_native_ep | 0.993x | 1.608x | 36/36 | 1.193x |
| make_unmake_full | 1.008x | 1.367x | 36/36 | 1.055x |
| materialize | 1.005x | 1.242x | 34/36 | 0.931x |
| perft_bulk_d4 | 1.038x | 1.386x | 35/36 | 0.969x |
| perft_full_d3 | 1.201x | 1.571x | 36/36 | 1.308x |
| polyglot_key | 0.993x | 31.602x | 12/12 | 16.247x |
| polyglot_recompute | 1.415x | 1.439x | 12/12 | 1.164x |
| repetition_key | 1.022x | 22.213x | 12/12 | 14.115x |
| replay_checked_native | 0.983x | 1.166x | 12/12 | 1.065x |
| replay_trusted_native | 1.033x | 0.777x | 4/12 | 0.528x |
| san_parse_all | 1.005x | 1.888x | 36/36 | 1.368x |
| san_render_native | 0.999x | 2.689x | 36/36 | 1.793x |
| snapshot | 0.998x | 1.161x | 19/36 | 0.876x |
| startpos | 0.999x | 1.214x | 5/6 | 0.998x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.528x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.539x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.565x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.598x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.683x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.719x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.758x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.846x |
| macos-15-native | snapshot | start | ferrum | 0.876x |
| ubuntu-24.04-pext | corpus_count | lichess300 | ultra | 0.908x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.917x |
| macos-15-native | materialize | kiwipete | ultra | 0.931x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.934x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.934x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.937x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.939x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.942x |
| macos-15-native | materialize | middlegame | ultra | 0.956x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.959x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.962x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.962x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.969x |
| macos-15-native | apply_children_full | tactical | chess | 0.976x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.981x |
| macos-15-native | snapshot | tactical | ferrum | 0.990x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.994x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.995x |
| macos-15-native | snapshot | endgame | ferrum | 0.996x |
| macos-15-native | snapshot | promotion | ferrum | 0.996x |
| windows-2025-native | startpos | start | shakmaty | 0.998x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.999x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2625 | shakmaty | 5209 | 1.984x |
| ubuntu-24.04-arm-native | 7376 | shakmaty | 9528 | 1.292x |
| ubuntu-24.04-native | 7363 | shakmaty | 12023 | 1.633x |
| ubuntu-24.04-pext | 7562 | shakmaty | 9454 | 1.250x |
| ubuntu-24.04-portable | 7444 | shakmaty | 11372 | 1.528x |
| windows-2025-native | 15100 | shakmaty | 24000 | 1.589x |

Cold wins: 6/6 (separate from native cases).
