| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.006x | 0.978x | 1.565x |
| materialize | 1.008x | 0.995x | 1.350x |
| perft_bulk_d4 | 1.034x | 1.016x | 1.438x |
| perft_full_d3 | 1.051x | 0.898x | 1.423x |
| fen_parse | 1.066x | 0.960x | 1.296x |
| fen_write_native_ep | 0.997x | 0.993x | 1.569x |
| snapshot | 1.075x | 1.066x | 0.966x |
| san_parse_all | 0.967x | 0.962x | 1.745x |
| san_render_native | 1.000x | 0.993x | 2.661x |
| apply_children_full | 0.963x | 0.944x | 1.109x |
| make_unmake_full | 1.027x | 1.005x | 1.607x |
| startpos | 0.897x | 0.897x | 1.127x |
| chess960_materialize | 1.002x | 1.002x | 1.499x |
| chess960_perft_d3 | 0.996x | 0.983x | 1.486x |
| polyglot_key | 1.035x | 1.000x | 26.494x |
| polyglot_recompute | 1.282x | 1.192x | 1.391x |
| repetition_key | 1.059x | 1.005x | 20.474x |
| corpus_count | 1.097x | 1.069x | 1.497x |
| corpus_materialize | 0.998x | 0.994x | 1.238x |
| corpus_uci_sorted | 0.997x | 0.994x | 1.460x |
| replay_trusted_native | 0.955x | 0.937x | 0.605x |
| replay_checked_native | 0.968x | 0.959x | 1.088x |

Cold first legal move list: 0.006 ms -> 0.004 ms (1.37x).
