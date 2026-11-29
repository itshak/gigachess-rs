| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.056x | 1.018x | 1.571x |
| materialize | 0.987x | 0.970x | 1.587x |
| perft_bulk_d4 | 1.046x | 1.004x | 1.225x |
| perft_full_d3 | 1.103x | 0.981x | 1.489x |
| fen_parse | 0.975x | 0.825x | 1.136x |
| fen_write_native_ep | 0.980x | 0.962x | 1.857x |
| snapshot | 0.549x | 0.547x | 1.000x |
| san_parse_all | 1.025x | 0.996x | 1.916x |
| san_render_native | 0.993x | 0.985x | 2.170x |
| apply_children_full | 0.955x | 0.913x | 1.279x |
| make_unmake_full | 0.954x | 0.936x | 1.145x |
| startpos | 0.691x | 0.691x | 1.156x |
| chess960_materialize | 0.983x | 0.974x | 1.581x |
| chess960_perft_d3 | 1.024x | 1.022x | 1.538x |
| polyglot_key | 1.140x | 1.002x | 39.380x |
| polyglot_recompute | 1.633x | 1.322x | 1.631x |
| repetition_key | 1.053x | 1.011x | 19.176x |
| corpus_count | 1.090x | 1.048x | 1.182x |
| corpus_materialize | 1.022x | 1.016x | 1.064x |
| corpus_uci_sorted | 1.010x | 1.008x | 1.553x |
| replay_trusted_native | 0.949x | 0.931x | 0.825x |
| replay_checked_native | 0.915x | 0.900x | 1.083x |

Cold first legal move list: 0.005 ms -> 0.005 ms (1.08x).
