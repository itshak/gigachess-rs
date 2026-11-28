| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.073x | 1.033x | 1.310x |
| materialize | 1.013x | 0.922x | 1.320x |
| perft_bulk_d4 | 1.064x | 0.994x | 1.311x |
| perft_full_d3 | 1.097x | 0.976x | 1.484x |
| fen_parse | 0.951x | 0.872x | 1.216x |
| fen_write_native_ep | 1.039x | 0.980x | 1.519x |
| snapshot | 1.011x | 0.997x | 0.999x |
| san_parse_all | 1.000x | 0.975x | 1.716x |
| san_render_native | 0.960x | 0.903x | 2.279x |
| apply_children_full | 1.047x | 0.992x | 1.329x |
| make_unmake_full | 1.017x | 0.970x | 1.321x |
| startpos | 0.999x | 0.999x | 1.285x |
| chess960_materialize | 0.934x | 0.922x | 1.473x |
| chess960_perft_d3 | 0.995x | 0.956x | 1.486x |
| polyglot_key | 0.978x | 0.972x | 32.223x |
| polyglot_recompute | 1.306x | 1.052x | 1.294x |
| repetition_key | 0.513x | 0.456x | 12.684x |
| corpus_count | 1.095x | 1.072x | 1.167x |
| corpus_materialize | 1.023x | 1.012x | 1.204x |
| corpus_uci_sorted | 0.998x | 0.993x | 1.596x |
| replay_trusted_native | 0.970x | 0.948x | 0.701x |
| replay_checked_native | 0.958x | 0.949x | 1.229x |

Cold first legal move list: 0.006 ms -> 0.006 ms (0.94x).
