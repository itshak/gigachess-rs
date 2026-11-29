| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.041x | 0.949x | 1.561x |
| materialize | 1.001x | 0.904x | 1.137x |
| perft_bulk_d4 | 1.076x | 0.996x | 1.461x |
| perft_full_d3 | 1.340x | 1.047x | 1.649x |
| fen_parse | 1.134x | 1.005x | 1.465x |
| fen_write_native_ep | 0.995x | 0.978x | 1.609x |
| snapshot | 1.007x | 0.999x | 1.137x |
| san_parse_all | 1.031x | 0.993x | 1.972x |
| san_render_native | 1.030x | 0.987x | 3.416x |
| apply_children_full | 0.975x | 0.870x | 1.262x |
| make_unmake_full | 1.004x | 0.968x | 1.267x |
| startpos | 1.000x | 1.000x | 1.001x |
| chess960_materialize | 0.992x | 0.980x | 1.351x |
| chess960_perft_d3 | 1.002x | 0.978x | 1.596x |
| polyglot_key | 1.011x | 0.994x | 20.369x |
| polyglot_recompute | 1.254x | 1.077x | 1.195x |
| repetition_key | 1.008x | 0.996x | 19.076x |
| corpus_count | 1.069x | 1.039x | 1.396x |
| corpus_materialize | 1.006x | 1.002x | 1.196x |
| corpus_uci_sorted | 0.965x | 0.962x | 1.480x |
| replay_trusted_native | 1.022x | 0.978x | 1.149x |
| replay_checked_native | 0.976x | 0.963x | 1.049x |

Cold first legal move list: 0.013 ms -> 0.013 ms (0.98x).
