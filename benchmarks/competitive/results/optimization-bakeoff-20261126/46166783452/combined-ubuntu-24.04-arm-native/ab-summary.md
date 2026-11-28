| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.013x | 0.987x | 1.569x |
| materialize | 1.010x | 0.998x | 1.336x |
| perft_bulk_d4 | 1.040x | 1.013x | 1.447x |
| perft_full_d3 | 1.136x | 1.009x | 1.514x |
| fen_parse | 1.015x | 0.941x | 1.231x |
| fen_write_native_ep | 1.002x | 0.997x | 1.568x |
| snapshot | 1.012x | 1.007x | 0.939x |
| san_parse_all | 0.999x | 0.996x | 1.815x |
| san_render_native | 1.004x | 0.985x | 2.709x |
| apply_children_full | 1.000x | 0.974x | 1.159x |
| make_unmake_full | 0.990x | 0.956x | 1.533x |
| startpos | 0.999x | 0.999x | 1.276x |
| chess960_materialize | 1.008x | 1.007x | 1.507x |
| chess960_perft_d3 | 1.017x | 1.002x | 1.518x |
| polyglot_key | 1.006x | 1.006x | 26.102x |
| polyglot_recompute | 1.306x | 1.216x | 1.414x |
| repetition_key | 1.008x | 1.000x | 19.620x |
| corpus_count | 1.115x | 1.107x | 1.474x |
| corpus_materialize | 1.013x | 1.005x | 1.234x |
| corpus_uci_sorted | 1.001x | 0.999x | 1.460x |
| replay_trusted_native | 1.025x | 1.025x | 0.637x |
| replay_checked_native | 1.013x | 1.009x | 1.140x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.03x).
