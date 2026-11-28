| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.015x | 0.924x | 1.632x |
| materialize | 1.002x | 0.907x | 1.054x |
| perft_bulk_d4 | 1.091x | 0.974x | 1.324x |
| perft_full_d3 | 1.155x | 0.950x | 1.526x |
| fen_parse | 0.914x | 0.813x | 1.212x |
| fen_write_native_ep | 0.947x | 0.721x | 1.674x |
| snapshot | 0.988x | 0.856x | 0.985x |
| san_parse_all | 1.024x | 0.890x | 1.787x |
| san_render_native | 1.063x | 0.930x | 2.798x |
| apply_children_full | 1.084x | 0.913x | 1.110x |
| make_unmake_full | 1.056x | 0.979x | 1.307x |
| startpos | 1.270x | 1.270x | 1.179x |
| chess960_materialize | 1.483x | 1.461x | 1.601x |
| chess960_perft_d3 | 1.133x | 1.023x | 1.628x |
| polyglot_key | 1.036x | 1.018x | 38.296x |
| polyglot_recompute | 1.495x | 1.484x | 1.375x |
| repetition_key | 1.126x | 0.896x | 20.359x |
| corpus_count | 1.139x | 1.100x | 1.418x |
| corpus_materialize | 1.084x | 0.913x | 1.075x |
| corpus_uci_sorted | 1.148x | 0.967x | 1.386x |
| replay_trusted_native | 1.395x | 1.248x | 0.711x |
| replay_checked_native | 0.987x | 0.959x | 1.261x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.86x).
