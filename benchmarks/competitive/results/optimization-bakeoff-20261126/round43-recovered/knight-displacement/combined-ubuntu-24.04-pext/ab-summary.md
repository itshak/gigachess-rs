| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.049x | 1.020x | 1.642x |
| materialize | 1.025x | 0.992x | 1.593x |
| perft_bulk_d4 | 1.054x | 1.041x | 1.284x |
| perft_full_d3 | 1.166x | 1.042x | 1.588x |
| fen_parse | 0.968x | 0.922x | 1.087x |
| fen_write_native_ep | 1.042x | 1.000x | 1.925x |
| snapshot | 0.999x | 0.997x | 1.154x |
| san_parse_all | 1.018x | 1.003x | 1.894x |
| san_render_native | 0.981x | 0.972x | 2.106x |
| apply_children_full | 0.975x | 0.941x | 1.303x |
| make_unmake_full | 0.945x | 0.900x | 1.115x |
| startpos | 0.894x | 0.894x | 1.120x |
| chess960_materialize | 0.945x | 0.931x | 1.425x |
| chess960_perft_d3 | 1.012x | 0.985x | 1.486x |
| polyglot_key | 1.089x | 1.000x | 41.341x |
| polyglot_recompute | 1.590x | 1.287x | 1.690x |
| repetition_key | 0.900x | 0.707x | 20.288x |
| corpus_count | 1.095x | 1.079x | 1.244x |
| corpus_materialize | 1.012x | 1.009x | 1.092x |
| corpus_uci_sorted | 0.976x | 0.973x | 1.571x |
| replay_trusted_native | 0.913x | 0.884x | 0.808x |
| replay_checked_native | 0.959x | 0.940x | 1.124x |

Cold first legal move list: 0.006 ms -> 0.006 ms (0.96x).
