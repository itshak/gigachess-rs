| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.055x | 1.000x | 1.351x |
| materialize | 1.002x | 0.988x | 1.775x |
| perft_bulk_d4 | 1.071x | 1.046x | 1.269x |
| perft_full_d3 | 1.162x | 1.035x | 1.547x |
| fen_parse | 0.924x | 0.752x | 1.071x |
| fen_write_native_ep | 1.000x | 0.996x | 1.938x |
| snapshot | 0.999x | 0.992x | 1.002x |
| san_parse_all | 0.995x | 0.970x | 1.906x |
| san_render_native | 1.005x | 0.987x | 2.147x |
| apply_children_full | 0.955x | 0.938x | 1.303x |
| make_unmake_full | 0.957x | 0.902x | 1.202x |
| startpos | 1.001x | 1.001x | 1.356x |
| chess960_materialize | 0.980x | 0.962x | 1.553x |
| chess960_perft_d3 | 1.017x | 1.005x | 1.531x |
| polyglot_key | 1.001x | 1.000x | 41.671x |
| polyglot_recompute | 1.607x | 1.279x | 1.546x |
| repetition_key | 1.042x | 1.000x | 24.269x |
| corpus_count | 1.136x | 1.105x | 1.345x |
| corpus_materialize | 1.005x | 1.001x | 1.160x |
| corpus_uci_sorted | 0.999x | 0.995x | 1.543x |
| replay_trusted_native | 1.024x | 0.985x | 0.926x |
| replay_checked_native | 1.007x | 0.982x | 1.187x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.82x).
