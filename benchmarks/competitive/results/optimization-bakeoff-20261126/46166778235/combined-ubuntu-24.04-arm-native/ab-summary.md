| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.013x | 0.984x | 1.590x |
| materialize | 1.016x | 1.003x | 1.352x |
| perft_bulk_d4 | 1.039x | 1.018x | 1.458x |
| perft_full_d3 | 1.133x | 1.007x | 1.512x |
| fen_parse | 1.010x | 0.931x | 1.237x |
| fen_write_native_ep | 1.001x | 0.998x | 1.590x |
| snapshot | 0.997x | 0.991x | 0.941x |
| san_parse_all | 0.998x | 0.995x | 1.836x |
| san_render_native | 1.003x | 0.994x | 2.721x |
| apply_children_full | 0.995x | 0.974x | 1.151x |
| make_unmake_full | 0.993x | 0.921x | 1.557x |
| startpos | 0.999x | 0.999x | 1.301x |
| chess960_materialize | 0.996x | 0.983x | 1.488x |
| chess960_perft_d3 | 1.022x | 1.011x | 1.526x |
| polyglot_key | 0.989x | 0.984x | 25.631x |
| polyglot_recompute | 1.305x | 1.212x | 1.413x |
| repetition_key | 1.003x | 1.001x | 19.105x |
| corpus_count | 1.091x | 1.063x | 1.489x |
| corpus_materialize | 1.004x | 0.998x | 1.227x |
| corpus_uci_sorted | 1.001x | 0.996x | 1.457x |
| replay_trusted_native | 0.979x | 0.972x | 0.624x |
| replay_checked_native | 1.012x | 1.011x | 1.137x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.91x).
