| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.040x | 0.998x | 1.631x |
| materialize | 0.935x | 0.891x | 1.584x |
| perft_bulk_d4 | 1.053x | 1.040x | 1.263x |
| perft_full_d3 | 1.233x | 1.052x | 1.690x |
| fen_parse | 1.012x | 0.965x | 1.076x |
| fen_write_native_ep | 0.965x | 0.948x | 2.056x |
| snapshot | 0.997x | 0.987x | 1.150x |
| san_parse_all | 1.118x | 1.103x | 1.876x |
| san_render_native | 0.988x | 0.978x | 2.142x |
| apply_children_full | 1.005x | 0.994x | 1.344x |
| make_unmake_full | 0.962x | 0.950x | 1.146x |
| startpos | 0.906x | 0.906x | 1.124x |
| chess960_materialize | 1.074x | 1.070x | 1.532x |
| chess960_perft_d3 | 1.014x | 0.990x | 1.497x |
| polyglot_key | 0.984x | 0.968x | 39.455x |
| polyglot_recompute | 1.666x | 1.351x | 1.621x |
| repetition_key | 0.980x | 0.956x | 18.922x |
| corpus_count | 1.215x | 1.121x | 1.294x |
| corpus_materialize | 1.005x | 1.002x | 1.103x |
| corpus_uci_sorted | 0.997x | 0.996x | 1.542x |
| replay_trusted_native | 1.008x | 0.990x | 0.888x |
| replay_checked_native | 1.015x | 1.006x | 1.158x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.82x).
