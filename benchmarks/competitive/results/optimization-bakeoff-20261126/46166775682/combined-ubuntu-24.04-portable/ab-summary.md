| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.057x | 1.001x | 1.371x |
| materialize | 0.934x | 0.904x | 1.671x |
| perft_bulk_d4 | 1.066x | 1.044x | 1.264x |
| perft_full_d3 | 1.167x | 1.039x | 1.549x |
| fen_parse | 1.008x | 0.963x | 1.234x |
| fen_write_native_ep | 0.998x | 0.962x | 1.918x |
| snapshot | 1.003x | 0.997x | 1.000x |
| san_parse_all | 1.007x | 0.998x | 1.933x |
| san_render_native | 0.999x | 0.991x | 2.162x |
| apply_children_full | 0.992x | 0.963x | 1.359x |
| make_unmake_full | 0.985x | 0.939x | 1.272x |
| startpos | 1.003x | 1.003x | 1.354x |
| chess960_materialize | 0.987x | 0.981x | 1.574x |
| chess960_perft_d3 | 1.015x | 1.001x | 1.519x |
| polyglot_key | 0.998x | 0.997x | 42.720x |
| polyglot_recompute | 1.587x | 1.264x | 1.613x |
| repetition_key | 0.878x | 0.732x | 21.523x |
| corpus_count | 1.142x | 1.108x | 1.347x |
| corpus_materialize | 0.994x | 0.989x | 1.132x |
| corpus_uci_sorted | 0.992x | 0.989x | 1.557x |
| replay_trusted_native | 0.996x | 0.948x | 0.926x |
| replay_checked_native | 0.993x | 0.980x | 1.137x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.89x).
