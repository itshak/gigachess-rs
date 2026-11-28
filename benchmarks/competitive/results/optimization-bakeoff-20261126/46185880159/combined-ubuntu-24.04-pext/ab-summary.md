| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.037x | 0.998x | 1.628x |
| materialize | 0.985x | 0.949x | 1.518x |
| perft_bulk_d4 | 1.047x | 1.018x | 1.258x |
| perft_full_d3 | 1.162x | 1.035x | 1.561x |
| fen_parse | 0.939x | 0.806x | 1.057x |
| fen_write_native_ep | 1.002x | 0.968x | 2.065x |
| snapshot | 1.002x | 0.990x | 1.005x |
| san_parse_all | 1.048x | 1.034x | 1.764x |
| san_render_native | 1.009x | 0.986x | 2.115x |
| apply_children_full | 0.923x | 0.836x | 1.226x |
| make_unmake_full | 0.907x | 0.878x | 1.083x |
| startpos | 1.244x | 1.244x | 1.246x |
| chess960_materialize | 0.994x | 0.987x | 1.503x |
| chess960_perft_d3 | 0.995x | 0.970x | 1.482x |
| polyglot_key | 1.060x | 0.999x | 39.901x |
| polyglot_recompute | 1.670x | 1.363x | 1.633x |
| repetition_key | 0.993x | 0.987x | 19.199x |
| corpus_count | 1.147x | 1.120x | 1.229x |
| corpus_materialize | 0.998x | 0.996x | 1.093x |
| corpus_uci_sorted | 0.992x | 0.988x | 1.564x |
| replay_trusted_native | 0.987x | 0.947x | 0.848x |
| replay_checked_native | 0.941x | 0.907x | 1.122x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.09x).
