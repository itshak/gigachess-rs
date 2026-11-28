| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.045x | 0.998x | 1.723x |
| materialize | 1.072x | 1.038x | 1.586x |
| perft_bulk_d4 | 1.059x | 1.019x | 1.264x |
| perft_full_d3 | 1.247x | 1.059x | 1.734x |
| fen_parse | 1.017x | 0.987x | 1.090x |
| fen_write_native_ep | 1.005x | 0.995x | 2.155x |
| snapshot | 0.999x | 0.989x | 0.999x |
| san_parse_all | 1.110x | 1.086x | 1.854x |
| san_render_native | 1.014x | 1.006x | 2.152x |
| apply_children_full | 0.979x | 0.949x | 1.293x |
| make_unmake_full | 0.964x | 0.937x | 1.148x |
| startpos | 1.118x | 1.118x | 1.252x |
| chess960_materialize | 1.016x | 1.012x | 1.527x |
| chess960_perft_d3 | 1.005x | 0.990x | 1.493x |
| polyglot_key | 0.954x | 0.923x | 37.868x |
| polyglot_recompute | 1.692x | 1.376x | 1.633x |
| repetition_key | 1.188x | 0.990x | 23.477x |
| corpus_count | 1.218x | 1.117x | 1.292x |
| corpus_materialize | 1.007x | 1.006x | 1.079x |
| corpus_uci_sorted | 0.999x | 0.997x | 1.566x |
| replay_trusted_native | 0.999x | 0.998x | 0.878x |
| replay_checked_native | 0.967x | 0.962x | 1.134x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.91x).
