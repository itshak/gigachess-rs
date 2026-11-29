| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.040x | 1.015x | 1.526x |
| materialize | 1.007x | 0.995x | 1.267x |
| perft_bulk_d4 | 1.056x | 1.033x | 1.418x |
| perft_full_d3 | 1.197x | 1.028x | 1.543x |
| fen_parse | 1.001x | 0.927x | 1.020x |
| fen_write_native_ep | 1.001x | 0.986x | 1.724x |
| snapshot | 1.000x | 0.999x | 1.249x |
| san_parse_all | 1.004x | 0.991x | 2.070x |
| san_render_native | 0.999x | 0.980x | 2.163x |
| apply_children_full | 0.997x | 0.963x | 1.336x |
| make_unmake_full | 0.975x | 0.923x | 1.249x |
| startpos | 1.008x | 1.008x | 1.250x |
| chess960_materialize | 1.006x | 1.001x | 1.440x |
| chess960_perft_d3 | 0.981x | 0.956x | 1.490x |
| polyglot_key | 1.003x | 1.003x | 27.881x |
| polyglot_recompute | 1.293x | 1.193x | 1.331x |
| repetition_key | 1.002x | 0.997x | 20.693x |
| corpus_count | 1.068x | 1.043x | 1.454x |
| corpus_materialize | 1.000x | 0.997x | 1.169x |
| corpus_uci_sorted | 0.983x | 0.981x | 1.712x |
| replay_trusted_native | 0.863x | 0.847x | 0.787x |
| replay_checked_native | 0.955x | 0.954x | 1.032x |

Cold first legal move list: 0.009 ms -> 0.008 ms (1.16x).
