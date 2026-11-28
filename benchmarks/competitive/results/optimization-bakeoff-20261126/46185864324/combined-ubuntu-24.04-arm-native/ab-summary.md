| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.015x | 0.982x | 1.568x |
| materialize | 1.009x | 0.998x | 1.342x |
| perft_bulk_d4 | 1.040x | 1.011x | 1.448x |
| perft_full_d3 | 1.130x | 1.009x | 1.508x |
| fen_parse | 1.012x | 0.935x | 1.233x |
| fen_write_native_ep | 1.000x | 0.995x | 1.572x |
| snapshot | 1.007x | 1.003x | 0.944x |
| san_parse_all | 0.998x | 0.991x | 1.818x |
| san_render_native | 1.003x | 0.990x | 2.699x |
| apply_children_full | 0.996x | 0.973x | 1.150x |
| make_unmake_full | 0.998x | 0.973x | 1.550x |
| startpos | 0.999x | 0.999x | 1.306x |
| chess960_materialize | 1.008x | 1.007x | 1.510x |
| chess960_perft_d3 | 1.017x | 1.003x | 1.517x |
| polyglot_key | 0.998x | 0.997x | 25.681x |
| polyglot_recompute | 1.306x | 1.214x | 1.415x |
| repetition_key | 1.003x | 0.999x | 18.898x |
| corpus_count | 1.094x | 1.064x | 1.487x |
| corpus_materialize | 1.008x | 1.007x | 1.237x |
| corpus_uci_sorted | 0.994x | 0.987x | 1.456x |
| replay_trusted_native | 1.024x | 1.024x | 0.638x |
| replay_checked_native | 1.009x | 1.006x | 1.138x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.87x).
