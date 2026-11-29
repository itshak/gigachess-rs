| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.039x | 0.983x | 1.565x |
| materialize | 0.999x | 0.973x | 1.579x |
| perft_bulk_d4 | 1.054x | 1.033x | 1.244x |
| perft_full_d3 | 1.168x | 1.048x | 1.592x |
| fen_parse | 1.033x | 0.942x | 1.211x |
| fen_write_native_ep | 1.048x | 1.014x | 2.101x |
| snapshot | 0.997x | 0.990x | 1.151x |
| san_parse_all | 1.026x | 1.006x | 1.952x |
| san_render_native | 1.008x | 0.983x | 2.148x |
| apply_children_full | 0.948x | 0.907x | 1.271x |
| make_unmake_full | 0.947x | 0.868x | 1.118x |
| startpos | 1.118x | 1.118x | 1.116x |
| chess960_materialize | 1.105x | 1.097x | 1.513x |
| chess960_perft_d3 | 0.996x | 0.974x | 1.487x |
| polyglot_key | 1.076x | 1.005x | 39.872x |
| polyglot_recompute | 1.589x | 1.279x | 1.615x |
| repetition_key | 1.251x | 1.120x | 23.436x |
| corpus_count | 1.188x | 1.105x | 1.316x |
| corpus_materialize | 0.982x | 0.980x | 1.066x |
| corpus_uci_sorted | 1.021x | 1.017x | 1.580x |
| replay_trusted_native | 0.913x | 0.896x | 0.815x |
| replay_checked_native | 0.951x | 0.922x | 1.092x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.88x).
