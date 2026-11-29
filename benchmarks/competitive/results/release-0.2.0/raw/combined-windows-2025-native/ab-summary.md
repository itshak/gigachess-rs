| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.275x | 1.125x | 1.626x |
| materialize | 1.121x | 1.029x | 1.283x |
| perft_bulk_d4 | 1.434x | 1.207x | 1.453x |
| perft_full_d3 | 2.527x | 1.993x | 1.540x |
| fen_parse | 1.060x | 0.984x | 1.183x |
| fen_write_native_ep | 1.531x | 1.324x | 1.569x |
| snapshot | 1.624x | 1.618x | 1.001x |
| san_parse_all | 2.073x | 1.963x | 1.970x |
| san_render_native | 1.992x | 1.637x | 3.861x |
| apply_children_full | 2.100x | 1.956x | 1.451x |
| make_unmake_full | 1.460x | 1.353x | 1.329x |
| startpos | 135.524x | 135.524x | 1.282x |
| chess960_materialize | 1.332x | 1.284x | 1.437x |
| chess960_perft_d3 | 1.590x | 1.573x | 1.533x |
| polyglot_key | 0.932x | 0.914x | 26.080x |
| polyglot_recompute | 1.284x | 1.174x | 1.327x |
| repetition_key | 1.397x | 1.321x | 20.113x |
| corpus_count | 1.171x | 1.001x | 1.461x |
| corpus_materialize | 1.039x | 1.035x | 1.167x |
| corpus_uci_sorted | 1.889x | 1.861x | 1.402x |
| replay_trusted_native | 2.091x | 1.722x | 0.778x |
| replay_checked_native | 1.738x | 1.523x | 1.003x |

Cold first legal move list: 234.432 ms -> 0.015 ms (15525.30x).
