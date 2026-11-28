| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.046x | 1.013x | 1.522x |
| materialize | 1.006x | 0.991x | 1.241x |
| perft_bulk_d4 | 1.058x | 1.031x | 1.451x |
| perft_full_d3 | 1.240x | 1.037x | 1.593x |
| fen_parse | 1.118x | 1.037x | 1.248x |
| fen_write_native_ep | 0.994x | 0.979x | 1.751x |
| snapshot | 1.386x | 1.384x | 1.249x |
| san_parse_all | 0.976x | 0.964x | 2.016x |
| san_render_native | 0.991x | 0.973x | 2.186x |
| apply_children_full | 1.010x | 0.967x | 1.331x |
| make_unmake_full | 1.060x | 1.043x | 1.336x |
| startpos | 1.000x | 1.000x | 1.251x |
| chess960_materialize | 0.972x | 0.963x | 1.366x |
| chess960_perft_d3 | 0.993x | 0.985x | 1.510x |
| polyglot_key | 1.020x | 0.999x | 26.392x |
| polyglot_recompute | 1.293x | 1.193x | 1.366x |
| repetition_key | 0.997x | 0.975x | 19.702x |
| corpus_count | 1.081x | 1.063x | 1.498x |
| corpus_materialize | 1.006x | 1.002x | 1.178x |
| corpus_uci_sorted | 0.986x | 0.985x | 1.801x |
| replay_trusted_native | 0.996x | 0.995x | 0.901x |
| replay_checked_native | 0.975x | 0.956x | 1.027x |

Cold first legal move list: 0.009 ms -> 0.007 ms (1.19x).
