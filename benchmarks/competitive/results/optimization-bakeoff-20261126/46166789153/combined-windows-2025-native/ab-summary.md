| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.978x | 0.932x | 1.516x |
| materialize | 0.981x | 0.936x | 1.166x |
| perft_bulk_d4 | 1.066x | 0.999x | 1.508x |
| perft_full_d3 | 1.167x | 0.943x | 1.511x |
| fen_parse | 0.868x | 0.801x | 1.193x |
| fen_write_native_ep | 0.985x | 0.910x | 1.580x |
| snapshot | 0.746x | 0.722x | 0.926x |
| san_parse_all | 0.932x | 0.890x | 1.835x |
| san_render_native | 1.024x | 0.960x | 3.386x |
| apply_children_full | 0.973x | 0.924x | 1.354x |
| make_unmake_full | 1.047x | 0.978x | 1.317x |
| startpos | 1.000x | 1.000x | 1.080x |
| chess960_materialize | 1.021x | 0.985x | 1.365x |
| chess960_perft_d3 | 0.994x | 0.976x | 1.581x |
| polyglot_key | 1.059x | 1.019x | 21.469x |
| polyglot_recompute | 1.209x | 1.021x | 1.144x |
| repetition_key | 1.065x | 1.030x | 19.232x |
| corpus_count | 1.087x | 1.042x | 1.362x |
| corpus_materialize | 1.004x | 1.000x | 1.204x |
| corpus_uci_sorted | 1.020x | 0.994x | 1.504x |
| replay_trusted_native | 0.848x | 0.701x | 0.963x |
| replay_checked_native | 0.911x | 0.906x | 0.999x |

Cold first legal move list: 0.014 ms -> 0.014 ms (1.01x).
