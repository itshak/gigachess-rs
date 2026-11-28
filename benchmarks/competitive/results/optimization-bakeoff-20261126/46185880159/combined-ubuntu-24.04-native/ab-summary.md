| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.064x | 1.018x | 1.570x |
| materialize | 1.009x | 0.988x | 1.634x |
| perft_bulk_d4 | 1.061x | 1.054x | 1.238x |
| perft_full_d3 | 1.165x | 1.044x | 1.570x |
| fen_parse | 0.977x | 0.931x | 1.096x |
| fen_write_native_ep | 0.966x | 0.896x | 1.838x |
| snapshot | 1.005x | 0.989x | 1.151x |
| san_parse_all | 1.017x | 0.986x | 1.896x |
| san_render_native | 0.990x | 0.976x | 2.122x |
| apply_children_full | 0.920x | 0.837x | 1.231x |
| make_unmake_full | 0.903x | 0.877x | 1.081x |
| startpos | 1.002x | 1.002x | 1.132x |
| chess960_materialize | 0.937x | 0.936x | 1.465x |
| chess960_perft_d3 | 1.004x | 0.977x | 1.508x |
| polyglot_key | 0.995x | 0.987x | 40.833x |
| polyglot_recompute | 1.617x | 1.311x | 1.672x |
| repetition_key | 1.152x | 0.956x | 22.991x |
| corpus_count | 1.238x | 1.136x | 1.349x |
| corpus_materialize | 1.006x | 0.997x | 1.056x |
| corpus_uci_sorted | 1.008x | 1.003x | 1.539x |
| replay_trusted_native | 1.009x | 0.977x | 0.899x |
| replay_checked_native | 0.953x | 0.935x | 1.163x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.06x).
