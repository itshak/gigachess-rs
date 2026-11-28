| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.858x | 0.632x | 1.519x |
| materialize | 0.909x | 0.747x | 1.143x |
| perft_bulk_d4 | 0.981x | 0.690x | 1.378x |
| perft_full_d3 | 0.979x | 0.766x | 1.507x |
| fen_parse | 0.912x | 0.806x | 1.248x |
| fen_write_native_ep | 0.976x | 0.809x | 1.740x |
| snapshot | 0.893x | 0.704x | 0.906x |
| san_parse_all | 0.944x | 0.825x | 1.811x |
| san_render_native | 0.968x | 0.812x | 2.945x |
| apply_children_full | 0.985x | 0.766x | 1.073x |
| make_unmake_full | 0.945x | 0.793x | 1.252x |
| startpos | 0.881x | 0.881x | 1.145x |
| chess960_materialize | 1.125x | 1.088x | 1.464x |
| chess960_perft_d3 | 1.081x | 1.063x | 1.487x |
| polyglot_key | 1.210x | 0.899x | 37.922x |
| polyglot_recompute | 1.857x | 1.631x | 1.654x |
| repetition_key | 1.118x | 1.090x | 20.588x |
| corpus_count | 1.099x | 1.048x | 1.365x |
| corpus_materialize | 0.843x | 0.804x | 1.197x |
| corpus_uci_sorted | 0.859x | 0.835x | 1.269x |
| replay_trusted_native | 0.936x | 0.845x | 0.667x |
| replay_checked_native | 0.907x | 0.847x | 1.270x |

Cold first legal move list: 0.003 ms -> 0.004 ms (0.65x).
