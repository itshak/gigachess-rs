| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.063x | 1.022x | 1.586x |
| materialize | 0.981x | 0.926x | 1.500x |
| perft_bulk_d4 | 1.070x | 1.059x | 1.249x |
| perft_full_d3 | 1.248x | 1.057x | 1.670x |
| fen_parse | 0.943x | 0.798x | 1.020x |
| fen_write_native_ep | 1.003x | 0.953x | 2.156x |
| snapshot | 1.006x | 0.992x | 1.000x |
| san_parse_all | 1.020x | 0.990x | 2.075x |
| san_render_native | 0.989x | 0.983x | 2.103x |
| apply_children_full | 0.984x | 0.963x | 1.328x |
| make_unmake_full | 0.968x | 0.916x | 1.148x |
| startpos | 0.885x | 0.885x | 0.996x |
| chess960_materialize | 0.981x | 0.967x | 1.421x |
| chess960_perft_d3 | 1.015x | 0.997x | 1.523x |
| polyglot_key | 1.000x | 0.998x | 39.939x |
| polyglot_recompute | 1.619x | 1.310x | 1.661x |
| repetition_key | 0.991x | 0.988x | 19.625x |
| corpus_count | 1.238x | 1.138x | 1.326x |
| corpus_materialize | 1.011x | 1.008x | 1.071x |
| corpus_uci_sorted | 1.022x | 1.020x | 1.581x |
| replay_trusted_native | 1.030x | 1.014x | 0.912x |
| replay_checked_native | 0.990x | 0.983x | 1.099x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.87x).
