| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.055x | 0.999x | 1.352x |
| materialize | 1.020x | 0.982x | 1.755x |
| perft_bulk_d4 | 1.067x | 1.037x | 1.263x |
| perft_full_d3 | 1.158x | 1.024x | 1.549x |
| fen_parse | 1.008x | 0.940x | 1.166x |
| fen_write_native_ep | 0.984x | 0.962x | 1.815x |
| snapshot | 0.998x | 0.991x | 1.003x |
| san_parse_all | 0.925x | 0.900x | 1.782x |
| san_render_native | 0.996x | 0.988x | 2.222x |
| apply_children_full | 0.999x | 0.991x | 1.397x |
| make_unmake_full | 0.994x | 0.971x | 1.261x |
| startpos | 0.997x | 0.997x | 1.431x |
| chess960_materialize | 1.044x | 1.029x | 1.563x |
| chess960_perft_d3 | 1.005x | 0.992x | 1.510x |
| polyglot_key | 1.073x | 0.997x | 42.110x |
| polyglot_recompute | 1.611x | 1.295x | 1.613x |
| repetition_key | 0.895x | 0.737x | 21.147x |
| corpus_count | 1.144x | 1.106x | 1.341x |
| corpus_materialize | 0.997x | 0.997x | 1.135x |
| corpus_uci_sorted | 0.993x | 0.993x | 1.534x |
| replay_trusted_native | 0.948x | 0.896x | 0.848x |
| replay_checked_native | 1.005x | 1.004x | 1.184x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.12x).
