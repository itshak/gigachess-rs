| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.018x | 0.970x | 1.329x |
| materialize | 0.973x | 0.942x | 1.341x |
| perft_bulk_d4 | 1.017x | 0.975x | 1.330x |
| perft_full_d3 | 1.059x | 0.968x | 1.351x |
| fen_parse | 0.979x | 0.896x | 1.245x |
| fen_write_native_ep | 0.919x | 0.877x | 1.591x |
| snapshot | 1.010x | 0.945x | 1.032x |
| san_parse_all | 0.929x | 0.873x | 1.869x |
| san_render_native | 1.013x | 0.966x | 2.332x |
| apply_children_full | 1.000x | 0.947x | 1.401x |
| make_unmake_full | 0.999x | 0.975x | 1.397x |
| startpos | 1.093x | 1.093x | 1.422x |
| chess960_materialize | 0.959x | 0.944x | 1.466x |
| chess960_perft_d3 | 0.963x | 0.946x | 1.503x |
| polyglot_key | 1.015x | 1.002x | 24.137x |
| polyglot_recompute | 1.147x | 1.050x | 1.167x |
| repetition_key | 1.010x | 0.954x | 19.121x |
| corpus_count | 1.082x | 1.081x | 1.390x |
| corpus_materialize | 0.994x | 0.991x | 1.191x |
| corpus_uci_sorted | 1.001x | 0.995x | 1.811x |
| replay_trusted_native | 0.931x | 0.914x | 0.803x |
| replay_checked_native | 0.927x | 0.926x | 1.060x |

Cold first legal move list: 0.008 ms -> 0.008 ms (1.02x).
