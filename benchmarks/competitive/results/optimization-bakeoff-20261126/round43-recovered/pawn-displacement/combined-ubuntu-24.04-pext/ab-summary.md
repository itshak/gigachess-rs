| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.058x | 1.003x | 1.596x |
| materialize | 1.006x | 0.994x | 1.202x |
| perft_bulk_d4 | 1.002x | 0.974x | 1.407x |
| perft_full_d3 | 1.303x | 1.036x | 1.561x |
| fen_parse | 1.262x | 1.178x | 1.212x |
| fen_write_native_ep | 0.961x | 0.831x | 1.847x |
| snapshot | 1.895x | 1.880x | 1.246x |
| san_parse_all | 0.999x | 0.984x | 2.180x |
| san_render_native | 0.996x | 0.972x | 2.134x |
| apply_children_full | 0.953x | 0.838x | 1.233x |
| make_unmake_full | 0.992x | 0.918x | 1.190x |
| startpos | 1.004x | 1.004x | 1.202x |
| chess960_materialize | 0.978x | 0.943x | 1.487x |
| chess960_perft_d3 | 0.992x | 0.978x | 1.579x |
| polyglot_key | 1.000x | 1.000x | 20.421x |
| polyglot_recompute | 1.225x | 1.064x | 1.248x |
| repetition_key | 1.010x | 0.999x | 18.966x |
| corpus_count | 1.071x | 1.048x | 1.466x |
| corpus_materialize | 1.000x | 1.000x | 1.275x |
| corpus_uci_sorted | 0.978x | 0.974x | 1.666x |
| replay_trusted_native | 0.952x | 0.951x | 1.120x |
| replay_checked_native | 0.963x | 0.952x | 1.103x |

Cold first legal move list: 0.007 ms -> 0.007 ms (1.09x).
