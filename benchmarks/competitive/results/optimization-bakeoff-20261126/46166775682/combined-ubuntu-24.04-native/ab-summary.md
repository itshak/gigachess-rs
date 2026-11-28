| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.082x | 1.039x | 1.572x |
| materialize | 0.997x | 0.990x | 1.513x |
| perft_bulk_d4 | 1.070x | 1.034x | 1.241x |
| perft_full_d3 | 1.249x | 1.052x | 1.693x |
| fen_parse | 1.026x | 1.001x | 1.306x |
| fen_write_native_ep | 0.943x | 0.898x | 1.924x |
| snapshot | 0.996x | 0.972x | 1.150x |
| san_parse_all | 1.026x | 1.014x | 1.790x |
| san_render_native | 1.003x | 0.998x | 2.129x |
| apply_children_full | 0.981x | 0.943x | 1.312x |
| make_unmake_full | 0.992x | 0.965x | 1.183x |
| startpos | 1.001x | 1.001x | 1.118x |
| chess960_materialize | 1.011x | 0.996x | 1.399x |
| chess960_perft_d3 | 1.013x | 1.004x | 1.523x |
| polyglot_key | 1.002x | 0.997x | 42.324x |
| polyglot_recompute | 1.614x | 1.290x | 1.630x |
| repetition_key | 1.319x | 1.285x | 33.766x |
| corpus_count | 1.386x | 1.127x | 1.284x |
| corpus_materialize | 1.003x | 1.002x | 1.041x |
| corpus_uci_sorted | 1.001x | 0.997x | 1.543x |
| replay_trusted_native | 1.042x | 1.037x | 0.877x |
| replay_checked_native | 1.007x | 0.996x | 1.164x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.87x).
