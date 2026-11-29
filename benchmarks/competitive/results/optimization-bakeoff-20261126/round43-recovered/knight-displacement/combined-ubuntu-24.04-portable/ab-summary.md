| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.054x | 0.996x | 1.366x |
| materialize | 0.986x | 0.954x | 1.736x |
| perft_bulk_d4 | 1.072x | 1.044x | 1.274x |
| perft_full_d3 | 1.134x | 1.053x | 1.500x |
| fen_parse | 1.119x | 1.068x | 1.192x |
| fen_write_native_ep | 0.988x | 0.972x | 1.790x |
| snapshot | 1.003x | 0.999x | 1.000x |
| san_parse_all | 0.986x | 0.962x | 1.878x |
| san_render_native | 0.998x | 0.972x | 2.216x |
| apply_children_full | 0.936x | 0.891x | 1.294x |
| make_unmake_full | 0.886x | 0.798x | 1.109x |
| startpos | 1.004x | 1.004x | 1.357x |
| chess960_materialize | 1.012x | 0.977x | 1.501x |
| chess960_perft_d3 | 0.994x | 0.967x | 1.499x |
| polyglot_key | 0.987x | 0.975x | 40.068x |
| polyglot_recompute | 1.583x | 1.248x | 1.523x |
| repetition_key | 1.081x | 0.894x | 21.962x |
| corpus_count | 1.191x | 1.115x | 1.335x |
| corpus_materialize | 0.994x | 0.988x | 1.141x |
| corpus_uci_sorted | 0.994x | 0.989x | 1.544x |
| replay_trusted_native | 0.867x | 0.860x | 0.779x |
| replay_checked_native | 0.958x | 0.943x | 1.127x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.13x).
