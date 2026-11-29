| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.014x | 0.961x | 1.508x |
| materialize | 1.062x | 1.024x | 1.557x |
| perft_bulk_d4 | 1.038x | 0.988x | 1.217x |
| perft_full_d3 | 1.020x | 0.931x | 1.532x |
| fen_parse | 0.992x | 0.962x | 1.152x |
| fen_write_native_ep | 0.912x | 0.867x | 1.754x |
| snapshot | 0.614x | 0.606x | 0.933x |
| san_parse_all | 0.993x | 0.970x | 1.844x |
| san_render_native | 1.018x | 0.986x | 2.136x |
| apply_children_full | 0.943x | 0.909x | 1.601x |
| make_unmake_full | 0.902x | 0.858x | 1.082x |
| startpos | 0.990x | 0.990x | 1.261x |
| chess960_materialize | 0.940x | 0.930x | 1.518x |
| chess960_perft_d3 | 0.981x | 0.974x | 1.478x |
| polyglot_key | 0.943x | 0.889x | 36.053x |
| polyglot_recompute | 1.543x | 1.254x | 1.553x |
| repetition_key | 0.999x | 0.992x | 19.071x |
| corpus_count | 1.180x | 1.111x | 1.281x |
| corpus_materialize | 1.010x | 1.006x | 1.078x |
| corpus_uci_sorted | 1.015x | 1.013x | 1.569x |
| replay_trusted_native | 0.961x | 0.960x | 0.830x |
| replay_checked_native | 0.898x | 0.892x | 1.073x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.86x).
