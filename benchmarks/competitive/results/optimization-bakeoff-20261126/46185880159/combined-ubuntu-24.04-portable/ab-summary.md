| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.056x | 0.996x | 1.381x |
| materialize | 1.001x | 0.985x | 1.355x |
| perft_bulk_d4 | 1.060x | 1.024x | 1.345x |
| perft_full_d3 | 1.233x | 1.042x | 1.608x |
| fen_parse | 0.827x | 0.706x | 1.065x |
| fen_write_native_ep | 1.010x | 0.996x | 1.714x |
| snapshot | 1.001x | 0.998x | 0.995x |
| san_parse_all | 0.991x | 0.968x | 2.117x |
| san_render_native | 0.973x | 0.915x | 2.169x |
| apply_children_full | 0.877x | 0.788x | 1.244x |
| make_unmake_full | 0.942x | 0.867x | 1.307x |
| startpos | 1.000x | 1.000x | 1.333x |
| chess960_materialize | 1.007x | 0.999x | 1.582x |
| chess960_perft_d3 | 1.011x | 0.991x | 1.582x |
| polyglot_key | 1.015x | 1.003x | 22.024x |
| polyglot_recompute | 1.202x | 1.044x | 1.179x |
| repetition_key | 0.997x | 0.985x | 20.065x |
| corpus_count | 1.080x | 1.065x | 1.320x |
| corpus_materialize | 1.019x | 1.005x | 1.356x |
| corpus_uci_sorted | 0.996x | 0.991x | 1.600x |
| replay_trusted_native | 0.935x | 0.932x | 1.005x |
| replay_checked_native | 0.965x | 0.943x | 1.104x |

Cold first legal move list: 0.007 ms -> 0.006 ms (1.20x).
