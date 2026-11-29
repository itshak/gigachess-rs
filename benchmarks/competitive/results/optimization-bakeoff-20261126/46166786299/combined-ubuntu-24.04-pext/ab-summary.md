| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.038x | 0.963x | 1.561x |
| materialize | 0.976x | 0.949x | 1.611x |
| perft_bulk_d4 | 1.041x | 0.947x | 1.227x |
| perft_full_d3 | 0.980x | 0.888x | 1.338x |
| fen_parse | 1.068x | 1.015x | 1.144x |
| fen_write_native_ep | 0.917x | 0.854x | 1.999x |
| snapshot | 0.750x | 0.731x | 0.750x |
| san_parse_all | 1.064x | 1.027x | 1.716x |
| san_render_native | 1.003x | 0.980x | 2.146x |
| apply_children_full | 0.958x | 0.921x | 1.324x |
| make_unmake_full | 0.945x | 0.914x | 1.131x |
| startpos | 0.887x | 0.887x | 0.994x |
| chess960_materialize | 0.934x | 0.922x | 1.329x |
| chess960_perft_d3 | 0.980x | 0.970x | 1.470x |
| polyglot_key | 0.994x | 0.990x | 39.359x |
| polyglot_recompute | 1.576x | 1.243x | 1.515x |
| repetition_key | 1.050x | 0.895x | 26.130x |
| corpus_count | 1.414x | 1.119x | 1.329x |
| corpus_materialize | 0.987x | 0.987x | 1.067x |
| corpus_uci_sorted | 0.980x | 0.975x | 1.532x |
| replay_trusted_native | 0.966x | 0.959x | 0.821x |
| replay_checked_native | 0.903x | 0.896x | 1.015x |

Cold first legal move list: 0.008 ms -> 0.007 ms (1.18x).
