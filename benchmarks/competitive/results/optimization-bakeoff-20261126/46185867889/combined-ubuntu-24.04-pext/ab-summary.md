| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.038x | 1.003x | 1.616x |
| materialize | 1.074x | 1.044x | 1.612x |
| perft_bulk_d4 | 1.054x | 1.021x | 1.262x |
| perft_full_d3 | 1.228x | 1.055x | 1.659x |
| fen_parse | 1.010x | 0.978x | 1.132x |
| fen_write_native_ep | 0.989x | 0.952x | 2.118x |
| snapshot | 0.997x | 0.988x | 0.998x |
| san_parse_all | 1.100x | 1.084x | 1.850x |
| san_render_native | 1.041x | 1.019x | 2.193x |
| apply_children_full | 0.966x | 0.951x | 1.277x |
| make_unmake_full | 0.963x | 0.928x | 1.150x |
| startpos | 1.244x | 1.244x | 1.238x |
| chess960_materialize | 1.143x | 1.138x | 1.524x |
| chess960_perft_d3 | 1.015x | 0.993x | 1.503x |
| polyglot_key | 0.983x | 0.961x | 38.326x |
| polyglot_recompute | 1.696x | 1.383x | 1.617x |
| repetition_key | 1.153x | 0.951x | 21.923x |
| corpus_count | 1.185x | 1.143x | 1.246x |
| corpus_materialize | 1.010x | 1.006x | 1.080x |
| corpus_uci_sorted | 1.015x | 1.014x | 1.576x |
| replay_trusted_native | 1.022x | 0.995x | 0.903x |
| replay_checked_native | 0.996x | 0.985x | 1.148x |

Cold first legal move list: 0.005 ms -> 0.005 ms (0.94x).
