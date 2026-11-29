| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.094x | 0.997x | 1.564x |
| materialize | 1.010x | 0.989x | 1.278x |
| perft_bulk_d4 | 1.094x | 1.015x | 1.424x |
| perft_full_d3 | 1.255x | 1.043x | 1.628x |
| fen_parse | 0.980x | 0.921x | 1.341x |
| fen_write_native_ep | 0.980x | 0.912x | 1.544x |
| snapshot | 1.036x | 0.987x | 1.000x |
| san_parse_all | 1.051x | 0.963x | 2.070x |
| san_render_native | 1.066x | 1.022x | 3.939x |
| apply_children_full | 1.003x | 0.960x | 1.382x |
| make_unmake_full | 1.020x | 0.964x | 1.343x |
| startpos | 0.993x | 0.993x | 1.242x |
| chess960_materialize | 1.052x | 1.015x | 1.312x |
| chess960_perft_d3 | 1.090x | 1.031x | 1.543x |
| polyglot_key | 0.957x | 0.918x | 25.987x |
| polyglot_recompute | 1.332x | 1.279x | 1.289x |
| repetition_key | 1.035x | 1.000x | 21.520x |
| corpus_count | 1.115x | 1.037x | 1.510x |
| corpus_materialize | 0.968x | 0.959x | 1.180x |
| corpus_uci_sorted | 1.049x | 1.033x | 1.390x |
| replay_trusted_native | 1.132x | 1.015x | 0.854x |
| replay_checked_native | 0.935x | 0.901x | 1.056x |

Cold first legal move list: 0.021 ms -> 0.014 ms (1.47x).
