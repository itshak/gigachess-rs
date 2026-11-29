| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.941x | 0.802x | 1.552x |
| materialize | 0.935x | 0.830x | 1.082x |
| perft_bulk_d4 | 1.021x | 0.808x | 1.317x |
| perft_full_d3 | 1.123x | 1.011x | 1.446x |
| fen_parse | 1.038x | 0.780x | 1.258x |
| fen_write_native_ep | 0.972x | 0.833x | 1.678x |
| snapshot | 1.031x | 0.691x | 0.903x |
| san_parse_all | 1.030x | 0.924x | 1.770x |
| san_render_native | 1.079x | 0.909x | 2.868x |
| apply_children_full | 0.944x | 0.810x | 1.068x |
| make_unmake_full | 1.095x | 0.936x | 1.408x |
| startpos | 1.113x | 1.113x | 1.240x |
| chess960_materialize | 1.093x | 1.087x | 1.455x |
| chess960_perft_d3 | 0.984x | 0.947x | 1.447x |
| polyglot_key | 1.174x | 1.076x | 40.931x |
| polyglot_recompute | 1.881x | 1.831x | 1.586x |
| repetition_key | 1.136x | 1.065x | 19.844x |
| corpus_count | 1.286x | 1.088x | 1.160x |
| corpus_materialize | 1.082x | 1.055x | 1.035x |
| corpus_uci_sorted | 1.100x | 1.025x | 1.315x |
| replay_trusted_native | 1.312x | 1.084x | 0.667x |
| replay_checked_native | 1.222x | 1.173x | 1.183x |

Cold first legal move list: 0.004 ms -> 0.007 ms (0.54x).
