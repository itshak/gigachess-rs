| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.054x | 0.923x | 1.621x |
| materialize | 1.007x | 0.931x | 1.083x |
| perft_bulk_d4 | 1.062x | 0.954x | 1.328x |
| perft_full_d3 | 1.135x | 0.964x | 1.515x |
| fen_parse | 1.013x | 0.921x | 1.284x |
| fen_write_native_ep | 1.061x | 0.905x | 1.725x |
| snapshot | 1.005x | 0.847x | 1.005x |
| san_parse_all | 1.007x | 0.895x | 1.765x |
| san_render_native | 0.937x | 0.839x | 2.701x |
| apply_children_full | 0.928x | 0.800x | 1.083x |
| make_unmake_full | 0.980x | 0.730x | 1.240x |
| startpos | 0.606x | 0.606x | 1.060x |
| chess960_materialize | 0.981x | 0.934x | 1.507x |
| chess960_perft_d3 | 1.012x | 0.976x | 1.460x |
| polyglot_key | 0.963x | 0.931x | 42.397x |
| polyglot_recompute | 1.555x | 1.222x | 1.578x |
| repetition_key | 1.060x | 0.944x | 20.726x |
| corpus_count | 1.029x | 0.891x | 1.234x |
| corpus_materialize | 1.041x | 0.976x | 1.076x |
| corpus_uci_sorted | 0.974x | 0.906x | 1.407x |
| replay_trusted_native | 1.068x | 1.011x | 0.685x |
| replay_checked_native | 1.096x | 1.043x | 1.305x |

Cold first legal move list: 0.003 ms -> 0.004 ms (0.78x).
