| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.897x | 0.722x | 1.437x |
| materialize | 0.961x | 0.783x | 1.030x |
| perft_bulk_d4 | 0.980x | 0.799x | 1.340x |
| perft_full_d3 | 0.945x | 0.732x | 1.314x |
| fen_parse | 0.863x | 0.747x | 1.125x |
| fen_write_native_ep | 1.084x | 0.797x | 1.696x |
| snapshot | 1.117x | 0.948x | 1.048x |
| san_parse_all | 1.007x | 0.870x | 1.845x |
| san_render_native | 0.954x | 0.838x | 2.889x |
| apply_children_full | 0.978x | 0.756x | 1.084x |
| make_unmake_full | 0.900x | 0.632x | 1.133x |
| startpos | 1.089x | 1.089x | 1.248x |
| chess960_materialize | 0.883x | 0.823x | 1.610x |
| chess960_perft_d3 | 0.748x | 0.725x | 1.191x |
| polyglot_key | 1.000x | 0.857x | 41.859x |
| polyglot_recompute | 1.429x | 1.080x | 1.462x |
| repetition_key | 1.251x | 1.094x | 21.174x |
| corpus_count | 1.137x | 1.078x | 1.336x |
| corpus_materialize | 1.223x | 1.220x | 1.205x |
| corpus_uci_sorted | 1.034x | 0.932x | 1.322x |
| replay_trusted_native | 0.943x | 0.915x | 0.605x |
| replay_checked_native | 1.031x | 1.022x | 1.246x |

Cold first legal move list: 0.005 ms -> 0.004 ms (1.12x).
