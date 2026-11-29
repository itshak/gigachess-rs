| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.010x | 0.979x | 1.565x |
| materialize | 1.003x | 0.988x | 1.353x |
| perft_bulk_d4 | 1.039x | 1.019x | 1.452x |
| perft_full_d3 | 1.134x | 1.015x | 1.520x |
| fen_parse | 1.017x | 0.939x | 1.244x |
| fen_write_native_ep | 0.993x | 0.984x | 1.559x |
| snapshot | 1.021x | 1.018x | 0.937x |
| san_parse_all | 0.999x | 0.996x | 1.829x |
| san_render_native | 1.004x | 1.003x | 2.687x |
| apply_children_full | 1.005x | 0.982x | 1.161x |
| make_unmake_full | 1.009x | 0.981x | 1.571x |
| startpos | 0.998x | 0.998x | 1.262x |
| chess960_materialize | 1.005x | 1.004x | 1.499x |
| chess960_perft_d3 | 1.018x | 1.010x | 1.522x |
| polyglot_key | 0.995x | 0.987x | 24.914x |
| polyglot_recompute | 1.369x | 1.279x | 1.479x |
| repetition_key | 0.981x | 0.962x | 18.761x |
| corpus_count | 1.088x | 1.056x | 1.480x |
| corpus_materialize | 1.000x | 0.998x | 1.235x |
| corpus_uci_sorted | 0.986x | 0.986x | 1.443x |
| replay_trusted_native | 1.036x | 1.030x | 0.648x |
| replay_checked_native | 1.020x | 1.012x | 1.155x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.83x).
