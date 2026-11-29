| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.058x | 0.746x | 1.509x |
| materialize | 1.055x | 0.921x | 1.146x |
| perft_bulk_d4 | 1.024x | 0.663x | 1.120x |
| perft_full_d3 | 1.172x | 0.826x | 1.406x |
| fen_parse | 1.118x | 0.782x | 1.175x |
| fen_write_native_ep | 1.094x | 0.841x | 1.781x |
| snapshot | 1.103x | 0.832x | 0.980x |
| san_parse_all | 1.073x | 0.847x | 1.826x |
| san_render_native | 1.042x | 0.662x | 2.763x |
| apply_children_full | 1.094x | 0.808x | 1.162x |
| make_unmake_full | 0.989x | 0.823x | 1.325x |
| startpos | 1.241x | 1.241x | 1.491x |
| chess960_materialize | 0.811x | 0.716x | 1.496x |
| chess960_perft_d3 | 0.661x | 0.637x | 1.428x |
| polyglot_key | 0.697x | 0.511x | 34.997x |
| polyglot_recompute | 1.439x | 1.187x | 1.748x |
| repetition_key | 0.883x | 0.793x | 21.789x |
| corpus_count | 0.844x | 0.742x | 1.307x |
| corpus_materialize | 0.918x | 0.839x | 1.167x |
| corpus_uci_sorted | 0.875x | 0.857x | 1.321x |
| replay_trusted_native | 0.919x | 0.914x | 0.660x |
| replay_checked_native | 0.984x | 0.936x | 1.386x |

Cold first legal move list: 0.005 ms -> 0.010 ms (0.46x).
