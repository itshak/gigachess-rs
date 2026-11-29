| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.011x | 0.984x | 1.575x |
| materialize | 1.017x | 1.004x | 1.344x |
| perft_bulk_d4 | 1.042x | 1.017x | 1.451x |
| perft_full_d3 | 1.129x | 1.007x | 1.500x |
| fen_parse | 1.015x | 0.940x | 1.239x |
| fen_write_native_ep | 1.000x | 0.999x | 1.585x |
| snapshot | 0.989x | 0.985x | 0.943x |
| san_parse_all | 1.003x | 0.993x | 1.833x |
| san_render_native | 0.988x | 0.961x | 2.663x |
| apply_children_full | 0.998x | 0.946x | 1.154x |
| make_unmake_full | 0.988x | 0.954x | 1.534x |
| startpos | 1.000x | 1.000x | 1.306x |
| chess960_materialize | 1.010x | 1.009x | 1.506x |
| chess960_perft_d3 | 1.017x | 1.001x | 1.525x |
| polyglot_key | 0.996x | 0.993x | 25.439x |
| polyglot_recompute | 1.371x | 1.285x | 1.486x |
| repetition_key | 1.002x | 0.998x | 19.018x |
| corpus_count | 1.091x | 1.066x | 1.504x |
| corpus_materialize | 1.002x | 0.999x | 1.235x |
| corpus_uci_sorted | 0.995x | 0.995x | 1.474x |
| replay_trusted_native | 1.048x | 1.042x | 0.663x |
| replay_checked_native | 1.030x | 1.027x | 1.158x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.87x).
