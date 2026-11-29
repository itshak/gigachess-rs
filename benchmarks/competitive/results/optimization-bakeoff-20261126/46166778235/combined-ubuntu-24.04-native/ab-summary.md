| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.057x | 1.012x | 1.579x |
| materialize | 1.074x | 1.042x | 1.584x |
| perft_bulk_d4 | 1.061x | 1.048x | 1.242x |
| perft_full_d3 | 1.235x | 1.057x | 1.673x |
| fen_parse | 0.996x | 0.964x | 1.149x |
| fen_write_native_ep | 0.993x | 0.958x | 2.039x |
| snapshot | 1.000x | 0.991x | 1.145x |
| san_parse_all | 1.007x | 0.994x | 1.898x |
| san_render_native | 1.006x | 0.994x | 2.129x |
| apply_children_full | 1.007x | 0.989x | 1.347x |
| make_unmake_full | 0.979x | 0.951x | 1.160x |
| startpos | 1.000x | 1.000x | 1.116x |
| chess960_materialize | 1.058x | 1.048x | 1.506x |
| chess960_perft_d3 | 1.019x | 1.003x | 1.528x |
| polyglot_key | 1.049x | 0.994x | 40.897x |
| polyglot_recompute | 1.619x | 1.308x | 1.669x |
| repetition_key | 1.034x | 1.005x | 20.290x |
| corpus_count | 1.229x | 1.134x | 1.333x |
| corpus_materialize | 1.006x | 1.003x | 1.069x |
| corpus_uci_sorted | 0.999x | 0.998x | 1.556x |
| replay_trusted_native | 1.009x | 0.998x | 0.871x |
| replay_checked_native | 1.005x | 0.993x | 1.157x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.85x).
