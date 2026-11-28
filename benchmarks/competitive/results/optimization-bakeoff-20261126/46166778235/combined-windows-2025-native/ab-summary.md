| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.028x | 0.939x | 1.545x |
| materialize | 1.030x | 0.892x | 1.243x |
| perft_bulk_d4 | 1.136x | 1.027x | 1.429x |
| perft_full_d3 | 1.245x | 1.131x | 1.616x |
| fen_parse | 0.983x | 0.860x | 1.295x |
| fen_write_native_ep | 0.986x | 0.880x | 1.515x |
| snapshot | 1.034x | 0.953x | 0.991x |
| san_parse_all | 1.042x | 0.974x | 2.147x |
| san_render_native | 1.028x | 0.999x | 3.902x |
| apply_children_full | 1.047x | 0.946x | 1.446x |
| make_unmake_full | 1.027x | 0.966x | 1.346x |
| startpos | 1.241x | 1.241x | 1.248x |
| chess960_materialize | 1.004x | 0.973x | 1.321x |
| chess960_perft_d3 | 1.018x | 1.016x | 1.527x |
| polyglot_key | 0.918x | 0.846x | 27.069x |
| polyglot_recompute | 1.302x | 1.199x | 1.317x |
| repetition_key | 0.903x | 0.840x | 20.137x |
| corpus_count | 1.072x | 1.047x | 1.475x |
| corpus_materialize | 1.013x | 1.008x | 1.184x |
| corpus_uci_sorted | 1.104x | 1.074x | 1.417x |
| replay_trusted_native | 0.971x | 0.904x | 0.814x |
| replay_checked_native | 0.999x | 0.988x | 1.078x |

Cold first legal move list: 0.016 ms -> 0.018 ms (0.89x).
