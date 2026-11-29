**PARTIAL — not a complete matrix.**

| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| ubuntu-24.04-arm-native | 78 | 78 | 12 | 87 |
| ubuntu-24.04-native | 82 | 82 | 13 | 87 |
| ubuntu-24.04-portable | 78 | 75 | 10 | 87 |
| windows-2025-native | 84 | 81 | 12 | 87 |
| ALL | 322 | 316 | 47 | 348 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.864x | 1.107x | 20/24 | 0.847x |
| chess960_materialize | 0.983x | 1.445x | 8/8 | 1.223x |
| chess960_perft_d3 | 0.991x | 1.521x | 8/8 | 1.395x |
| corpus_count | 1.079x | 1.357x | 6/8 | 0.969x |
| corpus_materialize | 0.994x | 1.161x | 8/8 | 1.025x |
| corpus_uci_sorted | 0.995x | 1.553x | 8/8 | 1.378x |
| count | 1.041x | 1.489x | 24/24 | 1.099x |
| fen_parse | 1.075x | 1.270x | 24/24 | 1.128x |
| fen_write_native_ep | 0.987x | 1.574x | 24/24 | 1.153x |
| make_unmake_full | 0.893x | 1.201x | 23/24 | 0.900x |
| materialize | 0.999x | 1.284x | 24/24 | 1.070x |
| perft_bulk_d4 | 1.065x | 1.374x | 24/24 | 1.108x |
| perft_full_d3 | 1.172x | 1.534x | 24/24 | 1.177x |
| polyglot_key | 0.999x | 30.563x | 8/8 | 16.361x |
| polyglot_recompute | 1.381x | 1.414x | 8/8 | 1.239x |
| repetition_key | 1.098x | 23.254x | 8/8 | 14.015x |
| replay_checked_native | 0.912x | 1.069x | 5/8 | 0.936x |
| replay_trusted_native | 0.849x | 0.626x | 1/8 | 0.424x |
| san_parse_all | 0.983x | 1.855x | 24/24 | 1.374x |
| san_render_native | 0.975x | 2.690x | 24/24 | 1.712x |
| snapshot | 0.998x | 1.154x | 16/24 | 0.942x |
| startpos | 0.990x | 1.204x | 3/4 | 0.991x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-portable | replay_trusted_native | lichess300 | shakmaty | 0.424x |
| windows-2025-native | replay_trusted_native | lichess300 | shakmaty | 0.430x |
| ubuntu-24.04-arm-native | replay_trusted_native | lichess300 | shakmaty | 0.529x |
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.554x |
| ubuntu-24.04-arm-native | replay_trusted_native | seeded | shakmaty | 0.570x |
| ubuntu-24.04-portable | replay_trusted_native | seeded | shakmaty | 0.839x |
| ubuntu-24.04-portable | apply_children_full | promotion | chess | 0.847x |
| ubuntu-24.04-portable | make_unmake_full | promotion | ultra | 0.900x |
| ubuntu-24.04-native | replay_trusted_native | seeded | shakmaty | 0.917x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.936x |
| ubuntu-24.04-arm-native | snapshot | tactical | ferrum | 0.942x |
| ubuntu-24.04-arm-native | snapshot | kiwipete | ferrum | 0.945x |
| ubuntu-24.04-arm-native | snapshot | promotion | ferrum | 0.948x |
| ubuntu-24.04-arm-native | snapshot | start | ferrum | 0.950x |
| ubuntu-24.04-arm-native | snapshot | middlegame | ferrum | 0.954x |
| ubuntu-24.04-arm-native | snapshot | endgame | ferrum | 0.955x |
| ubuntu-24.04-portable | corpus_count | lichess300 | ultra | 0.969x |
| windows-2025-native | corpus_count | lichess300 | ultra | 0.975x |
| ubuntu-24.04-arm-native | replay_checked_native | lichess300 | cozy | 0.979x |
| ubuntu-24.04-portable | snapshot | promotion | ferrum | 0.984x |
| ubuntu-24.04-native | replay_checked_native | seeded | cozy | 0.987x |
| ubuntu-24.04-portable | apply_children_full | endgame | chess | 0.987x |
| windows-2025-native | startpos | start | shakmaty | 0.991x |
| ubuntu-24.04-portable | snapshot | start | ferrum | 0.993x |
| ubuntu-24.04-portable | apply_children_full | tactical | ferrum | 0.994x |
| ubuntu-24.04-native | apply_children_full | promotion | cozy | 1.000x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| ubuntu-24.04-arm-native | 5584 | shakmaty | 8711 | 1.560x |
| ubuntu-24.04-native | 8576 | shakmaty | 10189 | 1.188x |
| ubuntu-24.04-portable | 7231 | shakmaty | 8613 | 1.191x |
| windows-2025-native | 16700 | shakmaty | 22500 | 1.347x |

Cold wins: 4/4 (separate from native cases).
