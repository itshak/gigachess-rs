| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.041x | 0.998x | 1.617x |
| materialize | 1.016x | 0.996x | 1.614x |
| perft_bulk_d4 | 1.063x | 1.039x | 1.270x |
| perft_full_d3 | 1.245x | 1.055x | 1.671x |
| fen_parse | 1.005x | 0.954x | 1.163x |
| fen_write_native_ep | 0.960x | 0.924x | 1.826x |
| snapshot | 1.000x | 0.997x | 1.154x |
| san_parse_all | 1.100x | 1.080x | 1.830x |
| san_render_native | 1.001x | 0.997x | 2.115x |
| apply_children_full | 0.985x | 0.943x | 1.317x |
| make_unmake_full | 1.021x | 0.988x | 1.231x |
| startpos | 1.001x | 1.001x | 1.118x |
| chess960_materialize | 0.937x | 0.936x | 1.417x |
| chess960_perft_d3 | 1.011x | 0.991x | 1.491x |
| polyglot_key | 0.986x | 0.971x | 38.758x |
| polyglot_recompute | 1.683x | 1.370x | 1.622x |
| repetition_key | 1.134x | 0.899x | 22.207x |
| corpus_count | 1.221x | 1.120x | 1.304x |
| corpus_materialize | 0.999x | 0.994x | 1.086x |
| corpus_uci_sorted | 1.003x | 1.002x | 1.574x |
| replay_trusted_native | 1.013x | 1.008x | 0.892x |
| replay_checked_native | 0.970x | 0.966x | 1.104x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.98x).
