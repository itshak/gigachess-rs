| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.012x | 0.984x | 1.579x |
| materialize | 1.012x | 1.001x | 1.336x |
| perft_bulk_d4 | 1.042x | 1.023x | 1.454x |
| perft_full_d3 | 1.126x | 1.008x | 1.501x |
| fen_parse | 1.015x | 0.931x | 1.239x |
| fen_write_native_ep | 1.001x | 0.998x | 1.564x |
| snapshot | 0.996x | 0.995x | 0.946x |
| san_parse_all | 1.000x | 0.994x | 1.828x |
| san_render_native | 0.990x | 0.976x | 2.656x |
| apply_children_full | 1.005x | 0.966x | 1.165x |
| make_unmake_full | 1.015x | 0.982x | 1.570x |
| startpos | 1.002x | 1.002x | 1.306x |
| chess960_materialize | 1.019x | 1.007x | 1.508x |
| chess960_perft_d3 | 1.020x | 1.015x | 1.520x |
| polyglot_key | 0.973x | 0.954x | 25.347x |
| polyglot_recompute | 1.304x | 1.210x | 1.408x |
| repetition_key | 0.979x | 0.958x | 19.181x |
| corpus_count | 1.087x | 1.055x | 1.486x |
| corpus_materialize | 1.001x | 0.998x | 1.224x |
| corpus_uci_sorted | 0.991x | 0.990x | 1.452x |
| replay_trusted_native | 1.023x | 1.010x | 0.642x |
| replay_checked_native | 1.028x | 1.024x | 1.163x |

Cold first legal move list: 0.006 ms -> 0.006 ms (0.96x).
