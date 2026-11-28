| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.957x | 0.847x | 1.514x |
| materialize | 0.961x | 0.880x | 1.130x |
| perft_bulk_d4 | 0.971x | 0.754x | 1.299x |
| perft_full_d3 | 1.010x | 0.747x | 1.393x |
| fen_parse | 1.021x | 0.867x | 1.353x |
| fen_write_native_ep | 0.947x | 0.729x | 1.791x |
| snapshot | 1.020x | 0.834x | 0.987x |
| san_parse_all | 0.992x | 0.933x | 1.694x |
| san_render_native | 1.028x | 0.886x | 2.919x |
| apply_children_full | 0.915x | 0.751x | 1.032x |
| make_unmake_full | 0.890x | 0.767x | 1.210x |
| startpos | 1.027x | 1.027x | 1.167x |
| chess960_materialize | 1.075x | 1.044x | 1.547x |
| chess960_perft_d3 | 1.043x | 1.009x | 1.549x |
| polyglot_key | 1.113x | 1.028x | 36.157x |
| polyglot_recompute | 1.811x | 1.543x | 1.536x |
| repetition_key | 1.134x | 1.094x | 21.279x |
| corpus_count | 1.165x | 1.161x | 1.223x |
| corpus_materialize | 1.218x | 1.087x | 1.165x |
| corpus_uci_sorted | 1.177x | 1.147x | 1.334x |
| replay_trusted_native | 1.214x | 1.187x | 0.661x |
| replay_checked_native | 1.195x | 1.158x | 1.366x |

Cold first legal move list: 0.004 ms -> 0.007 ms (0.51x).
