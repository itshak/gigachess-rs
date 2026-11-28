| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.054x | 1.018x | 1.571x |
| materialize | 1.040x | 1.020x | 1.579x |
| perft_bulk_d4 | 1.057x | 1.044x | 1.238x |
| perft_full_d3 | 1.237x | 1.067x | 1.670x |
| fen_parse | 1.005x | 0.963x | 1.157x |
| fen_write_native_ep | 0.992x | 0.967x | 2.037x |
| snapshot | 0.999x | 0.990x | 1.150x |
| san_parse_all | 1.008x | 1.000x | 1.889x |
| san_render_native | 0.983x | 0.978x | 2.164x |
| apply_children_full | 0.971x | 0.943x | 1.303x |
| make_unmake_full | 0.952x | 0.926x | 1.137x |
| startpos | 0.888x | 0.888x | 1.106x |
| chess960_materialize | 0.936x | 0.928x | 1.445x |
| chess960_perft_d3 | 1.021x | 1.004x | 1.536x |
| polyglot_key | 0.937x | 0.879x | 38.485x |
| polyglot_recompute | 1.627x | 1.313x | 1.658x |
| repetition_key | 0.974x | 0.952x | 19.082x |
| corpus_count | 1.223x | 1.128x | 1.335x |
| corpus_materialize | 1.003x | 0.999x | 1.062x |
| corpus_uci_sorted | 1.011x | 1.010x | 1.562x |
| replay_trusted_native | 1.027x | 1.014x | 0.900x |
| replay_checked_native | 0.949x | 0.948x | 1.155x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.83x).
