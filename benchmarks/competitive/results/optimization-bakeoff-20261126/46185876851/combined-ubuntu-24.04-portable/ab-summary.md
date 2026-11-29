| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.058x | 1.004x | 1.381x |
| materialize | 1.010x | 0.982x | 1.350x |
| perft_bulk_d4 | 1.053x | 1.037x | 1.332x |
| perft_full_d3 | 1.241x | 1.038x | 1.606x |
| fen_parse | 0.843x | 0.687x | 1.051x |
| fen_write_native_ep | 1.005x | 0.997x | 1.724x |
| snapshot | 0.999x | 0.997x | 0.994x |
| san_parse_all | 0.998x | 0.992x | 2.156x |
| san_render_native | 1.077x | 1.035x | 2.176x |
| apply_children_full | 1.026x | 0.832x | 1.339x |
| make_unmake_full | 1.061x | 0.964x | 1.363x |
| startpos | 1.002x | 1.002x | 1.334x |
| chess960_materialize | 0.964x | 0.936x | 1.568x |
| chess960_perft_d3 | 1.009x | 1.005x | 1.588x |
| polyglot_key | 1.002x | 0.999x | 21.879x |
| polyglot_recompute | 1.229x | 1.077x | 1.207x |
| repetition_key | 0.998x | 0.997x | 20.818x |
| corpus_count | 1.080x | 1.072x | 1.326x |
| corpus_materialize | 1.013x | 1.010x | 1.349x |
| corpus_uci_sorted | 1.004x | 1.002x | 1.606x |
| replay_trusted_native | 0.954x | 0.946x | 1.020x |
| replay_checked_native | 0.975x | 0.968x | 1.130x |

Cold first legal move list: 0.006 ms -> 0.006 ms (1.03x).
