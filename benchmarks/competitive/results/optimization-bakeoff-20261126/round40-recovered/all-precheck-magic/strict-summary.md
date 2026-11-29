**PARTIAL — not a complete matrix.**

| Platform | Wins | >=1.03x | >=2x | Total |
|---|---:|---:|---:|---:|
| ubuntu-24.04-native | 83 | 79 | 15 | 87 |
| ALL | 83 | 79 | 15 | 87 |

| Operation | vs paired baseline | vs fastest peer | Wins | Worst case |
|---|---:|---:|---:|---:|
| apply_children_full | 0.848x | 1.131x | 6/6 | 1.059x |
| chess960_materialize | 1.038x | 1.501x | 2/2 | 1.428x |
| chess960_perft_d3 | 1.008x | 1.513x | 2/2 | 1.394x |
| corpus_count | 1.184x | 1.316x | 2/2 | 1.109x |
| corpus_materialize | 0.980x | 1.051x | 2/2 | 1.022x |
| corpus_uci_sorted | 1.009x | 1.565x | 2/2 | 1.560x |
| count | 1.041x | 1.578x | 6/6 | 1.413x |
| fen_parse | 1.036x | 1.226x | 6/6 | 1.181x |
| fen_write_native_ep | 1.040x | 2.082x | 6/6 | 1.998x |
| make_unmake_full | 0.897x | 1.073x | 6/6 | 1.015x |
| materialize | 1.003x | 1.598x | 6/6 | 1.412x |
| perft_bulk_d4 | 1.070x | 1.243x | 5/6 | 0.944x |
| perft_full_d3 | 1.197x | 1.615x | 6/6 | 1.322x |
| polyglot_key | 1.018x | 40.008x | 2/2 | 32.255x |
| polyglot_recompute | 1.597x | 1.628x | 2/2 | 1.374x |
| repetition_key | 1.265x | 23.347x | 2/2 | 21.395x |
| replay_checked_native | 0.884x | 0.996x | 1/2 | 0.978x |
| replay_trusted_native | 0.855x | 0.752x | 0/2 | 0.592x |
| san_parse_all | 1.031x | 1.955x | 6/6 | 1.707x |
| san_render_native | 0.974x | 2.085x | 6/6 | 1.864x |
| snapshot | 1.005x | 1.154x | 6/6 | 1.150x |
| startpos | 0.904x | 1.122x | 1/1 | 1.122x |

| Platform | Operation | Case | Fastest peer | Ratio |
|---|---|---|---|---:|
| ubuntu-24.04-native | replay_trusted_native | lichess300 | shakmaty | 0.592x |
| ubuntu-24.04-native | perft_bulk_d4 | promotion | ultra | 0.944x |
| ubuntu-24.04-native | replay_trusted_native | seeded | shakmaty | 0.955x |
| ubuntu-24.04-native | replay_checked_native | lichess300 | cozy | 0.978x |

| Platform | Giga median (ns) | Fastest peer | Peer median (ns) | Ratio |
|---|---:|---|---:|---:|
| ubuntu-24.04-native | 6336 | shakmaty | 7296 | 1.152x |

Cold wins: 1/1 (separate from native cases).
