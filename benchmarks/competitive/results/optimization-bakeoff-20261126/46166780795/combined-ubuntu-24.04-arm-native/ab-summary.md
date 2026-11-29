| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.011x | 0.985x | 1.566x |
| materialize | 1.023x | 1.010x | 1.344x |
| perft_bulk_d4 | 1.033x | 1.011x | 1.441x |
| perft_full_d3 | 1.132x | 1.003x | 1.505x |
| fen_parse | 1.011x | 0.938x | 1.235x |
| fen_write_native_ep | 0.995x | 0.991x | 1.574x |
| snapshot | 0.989x | 0.985x | 0.946x |
| san_parse_all | 0.997x | 0.992x | 1.827x |
| san_render_native | 0.995x | 0.982x | 2.682x |
| apply_children_full | 0.992x | 0.960x | 1.149x |
| make_unmake_full | 0.998x | 0.987x | 1.553x |
| startpos | 1.000x | 1.000x | 1.305x |
| chess960_materialize | 1.003x | 0.997x | 1.502x |
| chess960_perft_d3 | 1.021x | 1.006x | 1.534x |
| polyglot_key | 1.006x | 0.997x | 25.236x |
| polyglot_recompute | 1.370x | 1.281x | 1.484x |
| repetition_key | 0.990x | 0.979x | 18.896x |
| corpus_count | 1.099x | 1.072x | 1.478x |
| corpus_materialize | 0.999x | 0.994x | 1.227x |
| corpus_uci_sorted | 0.998x | 0.996x | 1.460x |
| replay_trusted_native | 0.998x | 0.995x | 0.628x |
| replay_checked_native | 1.015x | 1.008x | 1.148x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.82x).
