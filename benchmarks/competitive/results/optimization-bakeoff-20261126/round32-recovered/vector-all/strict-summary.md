| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| macos-15-native | 80 | 74 | 13 | 87 |
| ubuntu-24.04-arm-native | 79 | 79 | 12 | 87 |
| ubuntu-24.04-native | 82 | 80 | 11 | 87 |
| ubuntu-24.04-pext | 85 | 85 | 14 | 87 |
| ubuntu-24.04-portable | 80 | 72 | 13 | 87 |
| windows-2025-native | 82 | 82 | 12 | 87 |
| ALL | 488 | 472 | 75 | 522 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.930x | 1.186x | 35/36 | 0.994x |
| chess960_materialize | 1.002x | 1.474x | 12/12 | 1.249x |
| chess960_perft_d3 | 0.989x | 1.486x | 12/12 | 1.344x |
| corpus_count | 1.125x | 1.386x | 11/12 | 0.919x |
| corpus_materialize | 0.975x | 1.130x | 11/12 | 0.997x |
| corpus_uci_sorted | 0.984x | 1.495x | 12/12 | 1.237x |
| count | 1.045x | 1.527x | 36/36 | 1.072x |
| fen_parse | 0.984x | 1.184x | 35/36 | 0.746x |
| fen_write_native_ep | 1.009x | 1.721x | 36/36 | 1.436x |
| make_unmake_full | 0.916x | 1.198x | 30/36 | 0.875x |
| materialize | 1.041x | 1.365x | 34/36 | 0.981x |
| perft_bulk_d4 | 1.038x | 1.321x | 34/36 | 0.951x |
| perft_full_d3 | 1.204x | 1.579x | 36/36 | 1.286x |
| polyglot_key | 0.987x | 33.936x | 12/12 | 15.978x |
| polyglot_recompute | 1.454x | 1.518x | 12/12 | 1.289x |
| repetition_key | 1.052x | 22.220x | 12/12 | 14.275x |
| replay_checked_native | 0.934x | 1.087x | 12/12 | 1.025x |
| replay_trusted_native | 0.941x | 0.719x | 2/12 | 0.488x |
| san_parse_all | 1.013x | 1.889x | 36/36 | 1.524x |
| san_render_native | 0.991x | 2.581x | 36/36 | 1.870x |
| snapshot | 1.004x | 1.129x | 27/36 | 0.941x |
| startpos | 0.976x | 1.196x | 5/6 | 0.982x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| macos-15-native | replay_trusted_native | lichess300 | shakmaty | 0.488x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.527x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.550x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.583x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.625x |
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.642x |
| ubuntu-24.04-pext | replay_trusted_native | lichess300 | shakmaty | 0.650x |
| macos-15-native | fen_parse | promotion | ultra | 0.746x |
| macos-15-native | replay_trusted_native | seeded | shakmaty | 0.786x |
| ubuntu-24.04-native | make_unmake_full | tactical | ultra | 0.875x |
| ubuntu-24.04-portable | make_unmake_full | tactical | ultra | 0.914x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.919x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.936x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.941x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.944x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.946x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.951x |
| ubuntu-24.04-native | make_unmake_full | kiwipete | ultra | 0.954x |
| ubuntu-24.04-native | make_unmake_full | promotion | ultra | 0.964x |
| ubuntu-24.04-portable | make_unmake_full | promotion | ultra | 0.964x |
| macos-15-native | materialize | kiwipete | ultra | 0.981x |
| windows-2025-native | startpos | start | shakmaty | 0.982x |
| windows-2025-native | make_unmake_full | promotion | ultra | 0.992x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.993x |
| ubuntu-24.04-portable | apply_children_full | promotion | chess | 0.994x |
| ubuntu-24.04-pext | replay_trusted_native | seeded | shakmaty | 0.994x |
| macos-15-native | perft_bulk_d4 | promotion | ultra | 0.995x |
| windows-2025-native | corpus_materialize | seeded | ultra | 0.997x |
| macos-15-native | materialize | middlegame | ultra | 0.997x |
| ubuntu-24.04-portable | snapshot | endgame | ferrum | 0.998x |
| macos-15-native | snapshot | kiwipete | ferrum | 0.998x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| macos-15-native | 2666 | shakmaty | 5708 | 2.141x |
| ubuntu-24.04-arm-native | 6504 | shakmaty | 8711 | 1.339x |
| ubuntu-24.04-native | 6282 | shakmaty | 8033 | 1.279x |
| ubuntu-24.04-pext | 7574 | shakmaty | 10219 | 1.349x |
| ubuntu-24.04-portable | 5102 | shakmaty | 6996 | 1.371x |
| windows-2025-native | 14100 | shakmaty | 21200 | 1.504x |

Cold wins: 6/6 (separate from native cases).
