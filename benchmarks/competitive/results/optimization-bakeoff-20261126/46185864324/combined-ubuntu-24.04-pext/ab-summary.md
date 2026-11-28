| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.011x | 0.991x | 1.560x |
| materialize | 1.014x | 0.968x | 1.200x |
| perft_bulk_d4 | 1.023x | 0.993x | 1.417x |
| perft_full_d3 | 1.335x | 1.061x | 1.603x |
| fen_parse | 0.817x | 0.762x | 0.985x |
| fen_write_native_ep | 0.999x | 0.996x | 1.820x |
| snapshot | 1.899x | 1.887x | 1.249x |
| san_parse_all | 1.000x | 0.984x | 2.189x |
| san_render_native | 0.999x | 0.978x | 2.134x |
| apply_children_full | 0.924x | 0.866x | 1.255x |
| make_unmake_full | 1.023x | 0.947x | 1.214x |
| startpos | 0.999x | 0.999x | 1.199x |
| chess960_materialize | 1.022x | 1.003x | 1.609x |
| chess960_perft_d3 | 0.944x | 0.916x | 1.530x |
| polyglot_key | 1.009x | 1.000x | 20.609x |
| polyglot_recompute | 1.237x | 1.068x | 1.264x |
| repetition_key | 1.004x | 1.004x | 18.831x |
| corpus_count | 1.048x | 1.008x | 1.431x |
| corpus_materialize | 0.987x | 0.976x | 1.226x |
| corpus_uci_sorted | 0.983x | 0.980x | 1.630x |
| replay_trusted_native | 0.937x | 0.926x | 1.129x |
| replay_checked_native | 0.970x | 0.964x | 1.051x |

Cold first legal move list: 0.006 ms -> 0.006 ms (0.95x).
