| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.029x | 0.961x | 1.558x |
| materialize | 0.956x | 0.810x | 1.115x |
| perft_bulk_d4 | 1.136x | 0.949x | 1.308x |
| perft_full_d3 | 1.187x | 0.814x | 1.456x |
| fen_parse | 1.030x | 0.930x | 1.206x |
| fen_write_native_ep | 1.017x | 0.762x | 1.703x |
| snapshot | 1.000x | 0.793x | 0.968x |
| san_parse_all | 1.088x | 1.006x | 1.729x |
| san_render_native | 1.030x | 0.970x | 2.877x |
| apply_children_full | 1.093x | 1.018x | 1.155x |
| make_unmake_full | 1.103x | 1.012x | 1.332x |
| startpos | 0.986x | 0.986x | 1.197x |
| chess960_materialize | 0.941x | 0.939x | 1.567x |
| chess960_perft_d3 | 0.953x | 0.932x | 1.527x |
| polyglot_key | 0.931x | 0.897x | 36.563x |
| polyglot_recompute | 1.418x | 1.206x | 1.629x |
| repetition_key | 0.858x | 0.822x | 20.863x |
| corpus_count | 0.886x | 0.789x | 1.119x |
| corpus_materialize | 0.947x | 0.821x | 1.047x |
| corpus_uci_sorted | 0.963x | 0.948x | 1.416x |
| replay_trusted_native | 0.895x | 0.876x | 0.650x |
| replay_checked_native | 0.884x | 0.712x | 1.213x |

Cold first legal move list: 0.007 ms -> 0.007 ms (0.95x).
