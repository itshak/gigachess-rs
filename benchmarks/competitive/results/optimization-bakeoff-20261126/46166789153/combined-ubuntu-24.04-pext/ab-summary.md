| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.039x | 1.008x | 1.530x |
| materialize | 0.991x | 0.973x | 1.282x |
| perft_bulk_d4 | 1.042x | 1.005x | 1.467x |
| perft_full_d3 | 1.069x | 0.848x | 1.396x |
| fen_parse | 0.955x | 0.838x | 1.156x |
| fen_write_native_ep | 0.971x | 0.916x | 1.669x |
| snapshot | 0.847x | 0.797x | 0.987x |
| san_parse_all | 0.942x | 0.910x | 1.954x |
| san_render_native | 1.019x | 0.972x | 2.244x |
| apply_children_full | 0.995x | 0.949x | 1.292x |
| make_unmake_full | 1.011x | 0.978x | 1.281x |
| startpos | 0.858x | 0.858x | 1.143x |
| chess960_materialize | 0.973x | 0.967x | 1.438x |
| chess960_perft_d3 | 0.996x | 0.995x | 1.473x |
| polyglot_key | 0.831x | 0.717x | 24.864x |
| polyglot_recompute | 1.291x | 1.189x | 1.340x |
| repetition_key | 0.970x | 0.915x | 20.331x |
| corpus_count | 1.066x | 1.053x | 1.538x |
| corpus_materialize | 0.988x | 0.981x | 1.224x |
| corpus_uci_sorted | 1.006x | 1.005x | 1.753x |
| replay_trusted_native | 0.961x | 0.940x | 0.865x |
| replay_checked_native | 0.886x | 0.870x | 0.980x |

Cold first legal move list: 0.008 ms -> 0.007 ms (1.04x).
