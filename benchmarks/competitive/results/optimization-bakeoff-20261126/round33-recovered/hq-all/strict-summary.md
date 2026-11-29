| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 78 | 74 | 11 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 10 | 87 |
| ubuntu-24.04-native | 78 | 73 | 14 | 87 |
| ubuntu-24.04-pext | 85 | 84 | 14 | 87 |
| ubuntu-24.04-portable | 77 | 75 | 9 | 87 |
| windows-2025-native | 84 | 81 | 11 | 87 |
| ALL | 481 | 466 | 69 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.940x | 1.221x | 35/36 | 0.995x |
| chess960_materialize | 0.914x | 1.380x | 12/12 | 1.274x |
| chess960_perft_d3 | 0.921x | 1.398x | 12/12 | 1.268x |
| corpus_count | 1.084x | 1.283x | 10/12 | 0.983x |
| corpus_materialize | 1.050x | 1.191x | 12/12 | 1.065x |
| corpus_uci_sorted | 1.029x | 1.534x | 12/12 | 1.379x |
| count | 0.856x | 1.245x | 34/36 | 0.969x |
| fen_parse | 0.975x | 1.167x | 33/36 | 0.937x |
| fen_write_native_ep | 0.977x | 1.675x | 36/36 | 1.268x |
| make_unmake_full | 0.999x | 1.304x | 36/36 | 1.033x |
| materialize | 0.981x | 1.189x | 32/36 | 0.909x |
| perft_bulk_d4 | 0.970x | 1.240x | 33/36 | 0.887x |
| perft_full_d3 | 1.225x | 1.586x | 36/36 | 1.297x |
| polyglot_key | 0.984x | 30.362x | 12/12 | 16.707x |
| polyglot_recompute | 1.446x | 1.473x | 12/12 | 1.204x |
| repetition_key | 1.016x | 21.567x | 12/12 | 14.569x |
| replay_checked_native | 1.008x | 1.176x | 12/12 | 1.002x |
| replay_trusted_native | 1.015x | 0.787x | 4/12 | 0.514x |
| san_parse_all | 1.009x | 1.879x | 36/36 | 1.364x |
| san_render_native | 0.980x | 2.584x | 36/36 | 1.683x |
| snapshot | 1.003x | 1.096x | 19/36 | 0.902x |
| startpos | 1.022x | 1.200x | 5/6 | 0.997x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.514x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.547x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.554x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.588x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.679x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.726x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.802x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.887x |
| ubuntu-24.04-arm-native | snapshot | promotion | chess | 0.902x |
| macos-15-native | materialize | tactical | ultra | 0.909x |
| macos-15-native | materialize | middlegame | ultra | 0.937x |
| ubuntu-24.04-native | fen_parse | endgame | ultra | 0.937x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.946x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.947x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | middlegame | chess | 0.950x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.953x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.956x |
| ubuntu-24.04-native | fen_parse | start | ultra | 0.960x |
| macos-15-native | materialize | kiwipete | ultra | 0.963x |
| ubuntu-24.04-portable | perft_bulk_d4 | kiwipete | ultra | 0.968x |
| ubuntu-24.04-portable | count | promotion | ferrum | 0.969x |
| macos-15-native | snapshot | promotion | ferrum | 0.974x |
| macos-15-native | snapshot | middlegame | ferrum | 0.976x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.983x |
| ubuntu-24.04-native | snapshot | tactical | cozy | 0.985x |
| ubuntu-24.04-portable | corpus_count | lichess300 | ultra | 0.987x |
| ubuntu-24.04-native | snapshot | endgame | chess | 0.989x |
| ubuntu-24.04-portable | snapshot | tactical | ferrum | 0.990x |
| ubuntu-24.04-native | perft_bulk_d4 | kiwipete | ultra | 0.990x |
| ubuntu-24.04-pext | count | middlegame | cozy | 0.991x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.991x |
| ubuntu-24.04-native | snapshot | kiwipete | cozy | 0.992x |
| ubuntu-24.04-portable | snapshot | kiwipete | ferrum | 0.993x |
| macos-15-native | apply_children_full | promotion | shakmaty | 0.995x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.995x |
| ubuntu-24.04-portable | snapshot | middlegame | ferrum | 0.996x |
| windows-2025-native | startpos | start | shakmaty | 0.997x |
| ubuntu-24.04-pext | materialize | kiwipete | ultra | 0.997x |
| ubuntu-24.04-native | fen_parse | promotion | ultra | 0.998x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2667 | shakmaty | 4417 | 1.656x |
| ubuntu-24.04-arm-native | 5527 | chess | 8520 | 1.542x |
| ubuntu-24.04-native | 5182 | shakmaty | 7379 | 1.424x |
| ubuntu-24.04-pext | 6620 | shakmaty | 10005 | 1.511x |
| ubuntu-24.04-portable | 7211 | shakmaty | 9885 | 1.371x |
| windows-2025-native | 12800 | ferrum | 18700 | 1.461x |

Cold wins: 6/6 (separate from native cases).
