| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.081x | 1.042x | 1.572x |
| materialize | 0.997x | 0.888x | 1.494x |
| perft_bulk_d4 | 1.062x | 1.044x | 1.234x |
| perft_full_d3 | 1.259x | 1.051x | 1.715x |
| fen_parse | 1.024x | 0.995x | 1.297x |
| fen_write_native_ep | 0.991x | 0.965x | 2.103x |
| snapshot | 1.000x | 1.000x | 1.003x |
| san_parse_all | 1.015x | 1.003x | 1.766x |
| san_render_native | 0.986x | 0.979x | 2.104x |
| apply_children_full | 0.975x | 0.966x | 1.330x |
| make_unmake_full | 0.960x | 0.942x | 1.150x |
| startpos | 0.893x | 0.893x | 1.000x |
| chess960_materialize | 1.048x | 0.988x | 1.450x |
| chess960_perft_d3 | 1.014x | 0.998x | 1.606x |
| polyglot_key | 1.006x | 1.000x | 40.725x |
| polyglot_recompute | 1.562x | 1.291x | 1.573x |
| repetition_key | 0.989x | 0.973x | 24.526x |
| corpus_count | 1.396x | 1.133x | 1.377x |
| corpus_materialize | 1.005x | 1.005x | 1.062x |
| corpus_uci_sorted | 1.000x | 0.997x | 1.554x |
| replay_trusted_native | 1.041x | 1.032x | 0.870x |
| replay_checked_native | 0.970x | 0.965x | 1.199x |

Cold first legal move list: 0.007 ms -> 0.007 ms (1.09x).
