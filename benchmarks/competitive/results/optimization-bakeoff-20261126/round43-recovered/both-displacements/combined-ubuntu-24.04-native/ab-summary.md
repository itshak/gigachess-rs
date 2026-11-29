| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.040x | 0.992x | 1.552x |
| materialize | 0.985x | 0.960x | 1.205x |
| perft_bulk_d4 | 1.045x | 1.010x | 1.331x |
| perft_full_d3 | 1.119x | 0.813x | 1.393x |
| fen_parse | 0.897x | 0.826x | 1.061x |
| fen_write_native_ep | 0.980x | 0.964x | 1.477x |
| snapshot | 0.986x | 0.973x | 1.443x |
| san_parse_all | 0.981x | 0.970x | 1.757x |
| san_render_native | 0.978x | 0.952x | 2.246x |
| apply_children_full | 0.925x | 0.809x | 1.279x |
| make_unmake_full | 0.933x | 0.874x | 1.135x |
| startpos | 0.974x | 0.974x | 1.250x |
| chess960_materialize | 0.939x | 0.924x | 1.499x |
| chess960_perft_d3 | 1.072x | 0.941x | 1.508x |
| polyglot_key | 0.980x | 0.971x | 35.937x |
| polyglot_recompute | 1.627x | 1.452x | 1.605x |
| repetition_key | 1.033x | 0.996x | 28.383x |
| corpus_count | 1.070x | 1.045x | 1.257x |
| corpus_materialize | 0.998x | 0.996x | 1.130x |
| corpus_uci_sorted | 1.019x | 0.981x | 1.669x |
| replay_trusted_native | 0.909x | 0.824x | 0.689x |
| replay_checked_native | 0.947x | 0.932x | 1.145x |

Cold first legal move list: 0.007 ms -> 0.006 ms (1.18x).
