| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.063x | 1.011x | 1.417x |
| materialize | 1.023x | 1.017x | 1.369x |
| perft_bulk_d4 | 1.083x | 1.027x | 1.345x |
| perft_full_d3 | 1.237x | 0.996x | 1.616x |
| fen_parse | 0.889x | 0.780x | 1.105x |
| fen_write_native_ep | 1.000x | 0.997x | 1.718x |
| snapshot | 1.001x | 0.999x | 1.131x |
| san_parse_all | 1.016x | 1.000x | 2.178x |
| san_render_native | 1.019x | 0.987x | 2.315x |
| apply_children_full | 0.920x | 0.805x | 1.310x |
| make_unmake_full | 0.966x | 0.927x | 1.351x |
| startpos | 0.997x | 0.997x | 1.331x |
| chess960_materialize | 1.003x | 0.996x | 1.654x |
| chess960_perft_d3 | 1.002x | 0.991x | 1.590x |
| polyglot_key | 1.003x | 1.001x | 21.760x |
| polyglot_recompute | 1.227x | 1.070x | 1.199x |
| repetition_key | 1.002x | 0.998x | 20.174x |
| corpus_count | 1.079x | 1.072x | 1.320x |
| corpus_materialize | 0.997x | 0.997x | 1.338x |
| corpus_uci_sorted | 1.003x | 0.994x | 1.608x |
| replay_trusted_native | 0.965x | 0.955x | 1.038x |
| replay_checked_native | 1.005x | 1.000x | 1.154x |

Cold first legal move list: 0.007 ms -> 0.007 ms (0.96x).
