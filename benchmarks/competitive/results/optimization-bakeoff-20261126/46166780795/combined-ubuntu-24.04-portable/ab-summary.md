| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.049x | 0.954x | 1.371x |
| materialize | 1.001x | 0.995x | 1.342x |
| perft_bulk_d4 | 1.058x | 1.049x | 1.377x |
| perft_full_d3 | 1.172x | 1.024x | 1.475x |
| fen_parse | 1.001x | 0.952x | 1.226x |
| fen_write_native_ep | 0.964x | 0.935x | 1.604x |
| snapshot | 1.001x | 0.997x | 1.016x |
| san_parse_all | 1.003x | 0.981x | 2.132x |
| san_render_native | 1.154x | 1.091x | 2.286x |
| apply_children_full | 0.982x | 0.940x | 1.327x |
| make_unmake_full | 0.994x | 0.984x | 1.401x |
| startpos | 1.004x | 1.004x | 1.330x |
| chess960_materialize | 0.987x | 0.963x | 1.440x |
| chess960_perft_d3 | 1.031x | 1.018x | 1.599x |
| polyglot_key | 1.000x | 0.995x | 27.648x |
| polyglot_recompute | 1.223x | 1.116x | 1.224x |
| repetition_key | 0.937x | 0.920x | 19.271x |
| corpus_count | 1.109x | 1.109x | 1.409x |
| corpus_materialize | 1.011x | 1.010x | 1.184x |
| corpus_uci_sorted | 1.005x | 0.992x | 1.733x |
| replay_trusted_native | 0.965x | 0.944x | 0.861x |
| replay_checked_native | 0.966x | 0.958x | 1.101x |

Cold first legal move list: 0.008 ms -> 0.009 ms (0.81x).
