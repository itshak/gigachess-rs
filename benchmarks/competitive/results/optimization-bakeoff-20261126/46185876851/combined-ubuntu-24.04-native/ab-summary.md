| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.055x | 1.008x | 1.546x |
| materialize | 0.990x | 0.977x | 1.304x |
| perft_bulk_d4 | 1.043x | 1.022x | 1.413x |
| perft_full_d3 | 1.213x | 1.017x | 1.549x |
| fen_parse | 1.099x | 1.013x | 1.223x |
| fen_write_native_ep | 0.960x | 0.908x | 1.665x |
| snapshot | 0.999x | 0.998x | 1.250x |
| san_parse_all | 0.977x | 0.964x | 1.991x |
| san_render_native | 0.976x | 0.943x | 2.131x |
| apply_children_full | 0.958x | 0.911x | 1.267x |
| make_unmake_full | 0.996x | 0.956x | 1.273x |
| startpos | 1.000x | 1.000x | 1.251x |
| chess960_materialize | 0.978x | 0.965x | 1.396x |
| chess960_perft_d3 | 0.998x | 0.987x | 1.514x |
| polyglot_key | 1.009x | 0.964x | 28.408x |
| polyglot_recompute | 1.298x | 1.199x | 1.365x |
| repetition_key | 1.041x | 1.007x | 21.514x |
| corpus_count | 1.068x | 1.048x | 1.489x |
| corpus_materialize | 1.007x | 0.995x | 1.185x |
| corpus_uci_sorted | 1.007x | 1.004x | 1.788x |
| replay_trusted_native | 0.987x | 0.967x | 0.932x |
| replay_checked_native | 0.961x | 0.957x | 1.044x |

Cold first legal move list: 0.009 ms -> 0.009 ms (0.99x).
