| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.012x | 0.986x | 1.568x |
| materialize | 1.018x | 1.012x | 1.342x |
| perft_bulk_d4 | 1.037x | 1.015x | 1.449x |
| perft_full_d3 | 1.135x | 1.005x | 1.511x |
| fen_parse | 1.017x | 0.940x | 1.235x |
| fen_write_native_ep | 0.996x | 0.987x | 1.561x |
| snapshot | 0.992x | 0.989x | 0.947x |
| san_parse_all | 0.998x | 0.994x | 1.827x |
| san_render_native | 0.999x | 0.987x | 2.671x |
| apply_children_full | 1.006x | 0.973x | 1.168x |
| make_unmake_full | 1.008x | 0.993x | 1.571x |
| startpos | 1.001x | 1.001x | 1.305x |
| chess960_materialize | 1.008x | 1.006x | 1.502x |
| chess960_perft_d3 | 1.018x | 1.007x | 1.517x |
| polyglot_key | 1.005x | 1.001x | 25.468x |
| polyglot_recompute | 1.362x | 1.273x | 1.476x |
| repetition_key | 1.005x | 1.000x | 19.126x |
| corpus_count | 1.093x | 1.063x | 1.495x |
| corpus_materialize | 1.001x | 0.997x | 1.232x |
| corpus_uci_sorted | 0.997x | 0.996x | 1.461x |
| replay_trusted_native | 1.004x | 0.998x | 0.623x |
| replay_checked_native | 1.019x | 1.017x | 1.158x |

Cold first legal move list: 0.006 ms -> 0.006 ms (1.00x).
