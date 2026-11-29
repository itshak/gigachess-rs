| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.194x | 0.740x | 1.643x |
| materialize | 1.152x | 0.938x | 0.969x |
| perft_bulk_d4 | 1.332x | 1.078x | 1.427x |
| perft_full_d3 | 1.011x | 0.849x | 1.129x |
| fen_parse | 1.023x | 0.862x | 1.106x |
| fen_write_native_ep | 1.163x | 0.978x | 1.696x |
| snapshot | 0.959x | 0.674x | 1.061x |
| san_parse_all | 1.088x | 0.746x | 1.903x |
| san_render_native | 1.071x | 0.857x | 2.673x |
| apply_children_full | 1.202x | 1.069x | 1.172x |
| make_unmake_full | 1.266x | 1.085x | 1.351x |
| startpos | 1.075x | 1.075x | 1.182x |
| chess960_materialize | 1.183x | 1.035x | 1.540x |
| chess960_perft_d3 | 1.286x | 1.241x | 1.529x |
| polyglot_key | 1.300x | 1.174x | 39.577x |
| polyglot_recompute | 1.843x | 1.458x | 1.511x |
| repetition_key | 1.269x | 1.242x | 20.189x |
| corpus_count | 1.396x | 1.229x | 1.320x |
| corpus_materialize | 1.071x | 1.033x | 1.102x |
| corpus_uci_sorted | 1.069x | 0.934x | 1.366x |
| replay_trusted_native | 1.125x | 1.049x | 0.633x |
| replay_checked_native | 1.048x | 1.008x | 1.134x |

Cold first legal move list: 0.005 ms -> 0.004 ms (1.42x).
