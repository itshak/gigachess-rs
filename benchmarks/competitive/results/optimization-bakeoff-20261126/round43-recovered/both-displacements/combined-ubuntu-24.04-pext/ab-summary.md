| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.047x | 1.019x | 1.617x |
| materialize | 0.912x | 0.835x | 1.450x |
| perft_bulk_d4 | 1.042x | 1.019x | 1.258x |
| perft_full_d3 | 1.163x | 1.054x | 1.578x |
| fen_parse | 0.970x | 0.945x | 1.140x |
| fen_write_native_ep | 0.988x | 0.975x | 1.964x |
| snapshot | 0.999x | 0.993x | 1.329x |
| san_parse_all | 0.920x | 0.898x | 1.715x |
| san_render_native | 0.979x | 0.967x | 2.136x |
| apply_children_full | 0.941x | 0.908x | 1.240x |
| make_unmake_full | 0.923x | 0.869x | 1.081x |
| startpos | 0.905x | 0.905x | 0.998x |
| chess960_materialize | 0.932x | 0.914x | 1.411x |
| chess960_perft_d3 | 1.004x | 0.973x | 1.468x |
| polyglot_key | 1.037x | 1.002x | 37.110x |
| polyglot_recompute | 1.587x | 1.285x | 1.643x |
| repetition_key | 1.051x | 1.011x | 22.370x |
| corpus_count | 1.091x | 1.070x | 1.243x |
| corpus_materialize | 0.998x | 0.992x | 1.075x |
| corpus_uci_sorted | 0.988x | 0.982x | 1.543x |
| replay_trusted_native | 0.926x | 0.886x | 0.819x |
| replay_checked_native | 0.958x | 0.953x | 1.080x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.27x).
