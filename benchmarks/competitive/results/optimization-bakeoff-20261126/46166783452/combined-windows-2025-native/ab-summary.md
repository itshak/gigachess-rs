| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.036x | 0.918x | 1.605x |
| materialize | 0.981x | 0.908x | 1.231x |
| perft_bulk_d4 | 0.946x | 0.676x | 1.355x |
| perft_full_d3 | 1.182x | 1.038x | 1.612x |
| fen_parse | 0.925x | 0.744x | 1.297x |
| fen_write_native_ep | 1.051x | 0.965x | 1.563x |
| snapshot | 0.951x | 0.746x | 1.000x |
| san_parse_all | 0.965x | 0.904x | 2.061x |
| san_render_native | 0.948x | 0.822x | 3.856x |
| apply_children_full | 0.953x | 0.869x | 1.369x |
| make_unmake_full | 0.965x | 0.865x | 1.339x |
| startpos | 1.003x | 1.003x | 1.245x |
| chess960_materialize | 1.018x | 1.008x | 1.372x |
| chess960_perft_d3 | 1.006x | 0.984x | 1.522x |
| polyglot_key | 1.057x | 1.023x | 29.573x |
| polyglot_recompute | 1.301x | 1.200x | 1.326x |
| repetition_key | 1.038x | 1.033x | 22.323x |
| corpus_count | 1.142x | 1.063x | 1.522x |
| corpus_materialize | 1.069x | 1.028x | 1.161x |
| corpus_uci_sorted | 1.136x | 1.053x | 1.398x |
| replay_trusted_native | 1.126x | 1.125x | 0.859x |
| replay_checked_native | 1.072x | 1.024x | 1.028x |

Cold first legal move list: 0.015 ms -> 0.014 ms (1.10x).
