| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.085x | 1.037x | 1.570x |
| materialize | 1.055x | 1.002x | 1.307x |
| perft_bulk_d4 | 1.069x | 1.024x | 1.400x |
| perft_full_d3 | 1.259x | 1.033x | 1.574x |
| fen_parse | 1.012x | 0.910x | 1.318x |
| fen_write_native_ep | 1.005x | 0.958x | 1.533x |
| snapshot | 1.006x | 0.987x | 0.998x |
| san_parse_all | 1.020x | 0.993x | 2.073x |
| san_render_native | 1.048x | 0.996x | 3.888x |
| apply_children_full | 1.008x | 0.928x | 1.358x |
| make_unmake_full | 1.017x | 0.955x | 1.352x |
| startpos | 0.994x | 0.994x | 1.282x |
| chess960_materialize | 1.077x | 0.983x | 1.349x |
| chess960_perft_d3 | 1.097x | 1.086x | 1.526x |
| polyglot_key | 1.116x | 1.088x | 29.369x |
| polyglot_recompute | 1.313x | 1.261x | 1.295x |
| repetition_key | 1.008x | 1.003x | 20.847x |
| corpus_count | 1.008x | 0.927x | 1.461x |
| corpus_materialize | 1.034x | 1.005x | 1.242x |
| corpus_uci_sorted | 0.983x | 0.963x | 1.392x |
| replay_trusted_native | 1.045x | 1.018x | 0.864x |
| replay_checked_native | 0.974x | 0.959x | 1.063x |

Cold first legal move list: 0.015 ms -> 0.016 ms (0.96x).
