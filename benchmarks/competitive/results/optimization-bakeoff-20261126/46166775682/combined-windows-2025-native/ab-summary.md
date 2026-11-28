| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.009x | 0.946x | 1.546x |
| materialize | 0.971x | 0.865x | 1.366x |
| perft_bulk_d4 | 1.032x | 0.971x | 1.241x |
| perft_full_d3 | 1.171x | 1.050x | 1.641x |
| fen_parse | 1.122x | 1.070x | 1.261x |
| fen_write_native_ep | 0.990x | 0.972x | 1.620x |
| snapshot | 0.864x | 0.753x | 0.973x |
| san_parse_all | 1.054x | 1.017x | 1.741x |
| san_render_native | 0.988x | 0.979x | 4.144x |
| apply_children_full | 0.970x | 0.936x | 1.341x |
| make_unmake_full | 0.964x | 0.919x | 1.232x |
| startpos | 1.005x | 1.005x | 0.995x |
| chess960_materialize | 0.963x | 0.944x | 1.409x |
| chess960_perft_d3 | 0.963x | 0.907x | 1.455x |
| polyglot_key | 1.020x | 1.005x | 43.320x |
| polyglot_recompute | 1.397x | 1.111x | 1.477x |
| repetition_key | 1.003x | 0.963x | 33.844x |
| corpus_count | 1.177x | 1.069x | 1.151x |
| corpus_materialize | 0.978x | 0.934x | 1.062x |
| corpus_uci_sorted | 0.964x | 0.914x | 1.492x |
| replay_trusted_native | 1.028x | 0.967x | 0.902x |
| replay_checked_native | 0.896x | 0.863x | 1.082x |

Cold first legal move list: 0.017 ms -> 0.020 ms (0.87x).
