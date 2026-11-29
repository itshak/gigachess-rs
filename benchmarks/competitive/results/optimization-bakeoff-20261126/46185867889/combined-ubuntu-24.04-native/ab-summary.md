| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.040x | 1.019x | 1.517x |
| materialize | 1.006x | 0.987x | 1.248x |
| perft_bulk_d4 | 1.048x | 1.021x | 1.427x |
| perft_full_d3 | 1.235x | 1.035x | 1.581x |
| fen_parse | 1.158x | 1.070x | 1.227x |
| fen_write_native_ep | 1.002x | 0.981x | 1.763x |
| snapshot | 1.000x | 0.999x | 1.250x |
| san_parse_all | 0.993x | 0.984x | 2.047x |
| san_render_native | 1.001x | 0.988x | 2.189x |
| apply_children_full | 0.980x | 0.969x | 1.297x |
| make_unmake_full | 1.040x | 1.009x | 1.327x |
| startpos | 0.991x | 0.991x | 1.244x |
| chess960_materialize | 0.977x | 0.964x | 1.385x |
| chess960_perft_d3 | 1.005x | 0.993x | 1.534x |
| polyglot_key | 0.942x | 0.924x | 26.608x |
| polyglot_recompute | 1.294x | 1.195x | 1.355x |
| repetition_key | 1.004x | 1.001x | 20.791x |
| corpus_count | 1.068x | 1.046x | 1.445x |
| corpus_materialize | 1.019x | 1.018x | 1.160x |
| corpus_uci_sorted | 0.991x | 0.983x | 1.704x |
| replay_trusted_native | 0.998x | 0.984x | 0.903x |
| replay_checked_native | 0.970x | 0.962x | 1.080x |

Cold first legal move list: 0.008 ms -> 0.009 ms (0.81x).
