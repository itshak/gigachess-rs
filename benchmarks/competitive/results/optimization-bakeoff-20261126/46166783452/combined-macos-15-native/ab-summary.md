| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.166x | 0.868x | 1.480x |
| materialize | 1.151x | 0.975x | 1.175x |
| perft_bulk_d4 | 1.135x | 0.854x | 1.324x |
| perft_full_d3 | 1.194x | 0.906x | 1.435x |
| fen_parse | 0.964x | 0.826x | 1.227x |
| fen_write_native_ep | 0.981x | 0.717x | 1.748x |
| snapshot | 0.973x | 0.847x | 1.001x |
| san_parse_all | 0.953x | 0.843x | 1.864x |
| san_render_native | 1.116x | 0.987x | 2.853x |
| apply_children_full | 0.966x | 0.788x | 1.071x |
| make_unmake_full | 0.810x | 0.538x | 1.177x |
| startpos | 1.120x | 1.120x | 1.345x |
| chess960_materialize | 1.091x | 0.915x | 1.834x |
| chess960_perft_d3 | 0.843x | 0.756x | 1.601x |
| polyglot_key | 0.839x | 0.748x | 35.714x |
| polyglot_recompute | 1.299x | 1.297x | 1.495x |
| repetition_key | 0.901x | 0.857x | 21.114x |
| corpus_count | 0.953x | 0.890x | 1.289x |
| corpus_materialize | 0.860x | 0.786x | 1.188x |
| corpus_uci_sorted | 1.096x | 1.075x | 1.343x |
| replay_trusted_native | 1.003x | 0.865x | 0.650x |
| replay_checked_native | 1.066x | 0.976x | 1.254x |

Cold first legal move list: 0.005 ms -> 0.007 ms (0.80x).
