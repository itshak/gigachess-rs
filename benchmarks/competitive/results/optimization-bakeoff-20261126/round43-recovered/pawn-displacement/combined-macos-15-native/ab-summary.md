| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.970x | 0.822x | 1.540x |
| materialize | 1.070x | 0.937x | 1.157x |
| perft_bulk_d4 | 1.077x | 0.928x | 1.313x |
| perft_full_d3 | 1.102x | 0.989x | 1.434x |
| fen_parse | 0.947x | 0.691x | 1.161x |
| fen_write_native_ep | 0.999x | 0.825x | 1.814x |
| snapshot | 0.963x | 0.909x | 1.057x |
| san_parse_all | 0.997x | 0.782x | 1.899x |
| san_render_native | 0.937x | 0.737x | 2.573x |
| apply_children_full | 0.988x | 0.892x | 1.190x |
| make_unmake_full | 0.886x | 0.736x | 1.267x |
| startpos | 1.333x | 1.333x | 1.219x |
| chess960_materialize | 1.072x | 0.988x | 1.563x |
| chess960_perft_d3 | 0.981x | 0.907x | 1.546x |
| polyglot_key | 1.087x | 0.979x | 38.699x |
| polyglot_recompute | 1.701x | 1.578x | 1.533x |
| repetition_key | 1.046x | 0.999x | 20.581x |
| corpus_count | 1.117x | 1.049x | 1.231x |
| corpus_materialize | 1.032x | 1.016x | 1.292x |
| corpus_uci_sorted | 1.064x | 1.016x | 1.341x |
| replay_trusted_native | 1.039x | 0.979x | 0.648x |
| replay_checked_native | 1.025x | 0.977x | 1.239x |

Cold first legal move list: 0.003 ms -> 0.003 ms (1.08x).
