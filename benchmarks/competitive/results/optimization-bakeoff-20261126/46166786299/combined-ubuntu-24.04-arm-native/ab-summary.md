| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.963x | 0.908x | 1.489x |
| materialize | 1.000x | 0.969x | 1.326x |
| perft_bulk_d4 | 1.002x | 0.960x | 1.404x |
| perft_full_d3 | 1.022x | 0.876x | 1.377x |
| fen_parse | 0.990x | 0.933x | 1.202x |
| fen_write_native_ep | 0.942x | 0.908x | 1.501x |
| snapshot | 1.076x | 1.070x | 0.964x |
| san_parse_all | 0.978x | 0.974x | 1.788x |
| san_render_native | 0.991x | 0.972x | 2.655x |
| apply_children_full | 1.010x | 0.986x | 1.167x |
| make_unmake_full | 0.970x | 0.928x | 1.517x |
| startpos | 0.812x | 0.812x | 0.996x |
| chess960_materialize | 0.996x | 0.995x | 1.485x |
| chess960_perft_d3 | 0.951x | 0.936x | 1.436x |
| polyglot_key | 1.015x | 0.982x | 26.135x |
| polyglot_recompute | 1.328x | 1.243x | 1.432x |
| repetition_key | 1.044x | 1.010x | 20.200x |
| corpus_count | 1.043x | 1.002x | 1.431x |
| corpus_materialize | 0.981x | 0.979x | 1.219x |
| corpus_uci_sorted | 1.004x | 1.004x | 1.461x |
| replay_trusted_native | 0.945x | 0.925x | 0.603x |
| replay_checked_native | 0.973x | 0.970x | 1.095x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.29x).
