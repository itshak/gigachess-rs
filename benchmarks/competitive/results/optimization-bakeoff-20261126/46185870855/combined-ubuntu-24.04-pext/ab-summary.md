| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.043x | 1.004x | 1.624x |
| materialize | 1.005x | 0.990x | 1.617x |
| perft_bulk_d4 | 1.046x | 1.019x | 1.249x |
| perft_full_d3 | 1.160x | 1.032x | 1.565x |
| fen_parse | 1.017x | 0.975x | 1.170x |
| fen_write_native_ep | 1.020x | 0.997x | 1.921x |
| snapshot | 0.992x | 0.981x | 0.991x |
| san_parse_all | 1.156x | 1.140x | 1.935x |
| san_render_native | 1.000x | 0.983x | 2.152x |
| apply_children_full | 0.998x | 0.942x | 1.327x |
| make_unmake_full | 0.995x | 0.958x | 1.198x |
| startpos | 1.108x | 1.108x | 1.251x |
| chess960_materialize | 1.001x | 0.987x | 1.493x |
| chess960_perft_d3 | 1.009x | 0.983x | 1.491x |
| polyglot_key | 0.993x | 0.985x | 39.807x |
| polyglot_recompute | 1.671x | 1.352x | 1.655x |
| repetition_key | 0.990x | 0.976x | 19.215x |
| corpus_count | 1.154x | 1.128x | 1.228x |
| corpus_materialize | 1.014x | 1.008x | 1.089x |
| corpus_uci_sorted | 0.996x | 0.992x | 1.567x |
| replay_trusted_native | 1.011x | 1.008x | 0.889x |
| replay_checked_native | 0.991x | 0.987x | 1.123x |

Cold first legal move list: 0.006 ms -> 0.005 ms (1.15x).
