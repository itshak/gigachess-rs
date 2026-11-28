| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.012x | 0.983x | 1.568x |
| materialize | 1.009x | 0.989x | 1.345x |
| perft_bulk_d4 | 1.041x | 1.015x | 1.462x |
| perft_full_d3 | 1.130x | 1.009x | 1.509x |
| fen_parse | 1.012x | 0.944x | 1.236x |
| fen_write_native_ep | 1.000x | 0.998x | 1.565x |
| snapshot | 1.010x | 1.003x | 0.949x |
| san_parse_all | 0.999x | 0.993x | 1.815x |
| san_render_native | 1.003x | 0.998x | 2.673x |
| apply_children_full | 1.007x | 0.989x | 1.162x |
| make_unmake_full | 1.022x | 1.010x | 1.597x |
| startpos | 0.998x | 0.998x | 1.301x |
| chess960_materialize | 1.008x | 1.007x | 1.507x |
| chess960_perft_d3 | 1.021x | 1.011x | 1.521x |
| polyglot_key | 1.008x | 1.006x | 25.719x |
| polyglot_recompute | 1.364x | 1.275x | 1.477x |
| repetition_key | 1.015x | 1.001x | 19.482x |
| corpus_count | 1.087x | 1.054x | 1.487x |
| corpus_materialize | 0.999x | 0.998x | 1.222x |
| corpus_uci_sorted | 0.978x | 0.977x | 1.432x |
| replay_trusted_native | 1.018x | 1.018x | 0.637x |
| replay_checked_native | 1.026x | 1.020x | 1.154x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.85x).
