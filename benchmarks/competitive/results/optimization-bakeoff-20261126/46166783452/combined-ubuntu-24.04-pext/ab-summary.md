| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.039x | 0.998x | 1.632x |
| materialize | 1.018x | 1.009x | 1.628x |
| perft_bulk_d4 | 1.051x | 1.033x | 1.275x |
| perft_full_d3 | 1.232x | 1.048x | 1.677x |
| fen_parse | 1.013x | 0.981x | 1.084x |
| fen_write_native_ep | 0.998x | 0.984x | 2.155x |
| snapshot | 0.995x | 0.988x | 1.148x |
| san_parse_all | 1.112x | 1.083x | 1.870x |
| san_render_native | 0.999x | 0.995x | 2.164x |
| apply_children_full | 0.968x | 0.935x | 1.304x |
| make_unmake_full | 0.958x | 0.907x | 1.150x |
| startpos | 0.996x | 0.996x | 1.110x |
| chess960_materialize | 0.996x | 0.993x | 1.528x |
| chess960_perft_d3 | 1.007x | 0.981x | 1.490x |
| polyglot_key | 0.975x | 0.954x | 38.302x |
| polyglot_recompute | 1.653x | 1.339x | 1.612x |
| repetition_key | 0.968x | 0.939x | 18.802x |
| corpus_count | 1.217x | 1.116x | 1.306x |
| corpus_materialize | 1.000x | 0.997x | 1.095x |
| corpus_uci_sorted | 1.000x | 0.998x | 1.564x |
| replay_trusted_native | 1.033x | 1.022x | 0.915x |
| replay_checked_native | 0.981x | 0.972x | 1.116x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.93x).
