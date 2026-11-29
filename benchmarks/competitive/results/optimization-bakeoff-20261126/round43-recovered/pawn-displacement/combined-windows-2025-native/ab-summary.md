| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.085x | 1.050x | 1.549x |
| materialize | 1.042x | 1.028x | 1.196x |
| perft_bulk_d4 | 1.053x | 1.015x | 1.318x |
| perft_full_d3 | 1.389x | 1.263x | 1.630x |
| fen_parse | 1.119x | 0.996x | 1.357x |
| fen_write_native_ep | 0.965x | 0.863x | 1.410x |
| snapshot | 1.038x | 1.017x | 1.509x |
| san_parse_all | 1.011x | 0.976x | 1.964x |
| san_render_native | 1.021x | 0.989x | 4.153x |
| apply_children_full | 0.954x | 0.872x | 1.299x |
| make_unmake_full | 0.909x | 0.735x | 1.133x |
| startpos | 1.046x | 1.046x | 1.000x |
| chess960_materialize | 1.029x | 1.027x | 1.463x |
| chess960_perft_d3 | 1.021x | 1.010x | 1.489x |
| polyglot_key | 0.962x | 0.920x | 33.395x |
| polyglot_recompute | 1.585x | 1.335x | 1.476x |
| repetition_key | 1.196x | 1.110x | 27.443x |
| corpus_count | 1.125x | 1.066x | 1.278x |
| corpus_materialize | 1.044x | 1.016x | 1.089x |
| corpus_uci_sorted | 1.015x | 1.003x | 1.374x |
| replay_trusted_native | 0.931x | 0.852x | 0.656x |
| replay_checked_native | 0.965x | 0.941x | 1.127x |

Cold first legal move list: 0.010 ms -> 0.014 ms (0.68x).
