| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.056x | 0.994x | 1.374x |
| materialize | 0.987x | 0.969x | 1.651x |
| perft_bulk_d4 | 1.071x | 1.042x | 1.272x |
| perft_full_d3 | 1.133x | 1.048x | 1.498x |
| fen_parse | 1.071x | 1.008x | 1.133x |
| fen_write_native_ep | 0.991x | 0.967x | 1.859x |
| snapshot | 1.000x | 0.989x | 1.000x |
| san_parse_all | 0.926x | 0.913x | 1.763x |
| san_render_native | 1.011x | 0.978x | 2.258x |
| apply_children_full | 0.928x | 0.895x | 1.241x |
| make_unmake_full | 0.888x | 0.821x | 1.121x |
| startpos | 1.017x | 1.017x | 1.427x |
| chess960_materialize | 0.962x | 0.928x | 1.517x |
| chess960_perft_d3 | 1.001x | 0.975x | 1.499x |
| polyglot_key | 0.954x | 0.911x | 39.313x |
| polyglot_recompute | 1.610x | 1.281x | 1.538x |
| repetition_key | 0.950x | 0.909x | 19.600x |
| corpus_count | 1.191x | 1.120x | 1.343x |
| corpus_materialize | 1.006x | 1.003x | 1.151x |
| corpus_uci_sorted | 0.993x | 0.993x | 1.548x |
| replay_trusted_native | 0.922x | 0.899x | 0.832x |
| replay_checked_native | 0.970x | 0.965x | 1.130x |

Cold first legal move list: 0.006 ms -> 0.008 ms (0.71x).
