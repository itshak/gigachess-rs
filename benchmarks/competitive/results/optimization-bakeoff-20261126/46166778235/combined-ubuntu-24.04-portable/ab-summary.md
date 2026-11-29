| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.071x | 0.984x | 1.341x |
| materialize | 1.031x | 1.005x | 1.334x |
| perft_bulk_d4 | 1.087x | 1.057x | 1.329x |
| perft_full_d3 | 1.244x | 0.995x | 1.643x |
| fen_parse | 0.877x | 0.797x | 1.174x |
| fen_write_native_ep | 1.000x | 0.983x | 1.454x |
| snapshot | 1.001x | 0.967x | 1.001x |
| san_parse_all | 1.009x | 0.988x | 1.718x |
| san_render_native | 1.029x | 0.989x | 2.372x |
| apply_children_full | 0.995x | 0.965x | 1.266x |
| make_unmake_full | 1.007x | 0.992x | 1.299x |
| startpos | 1.010x | 1.010x | 1.281x |
| chess960_materialize | 0.934x | 0.836x | 1.421x |
| chess960_perft_d3 | 1.040x | 1.040x | 1.532x |
| polyglot_key | 0.992x | 0.976x | 32.308x |
| polyglot_recompute | 1.367x | 1.099x | 1.379x |
| repetition_key | 0.841x | 0.786x | 20.861x |
| corpus_count | 1.113x | 1.102x | 1.209x |
| corpus_materialize | 0.972x | 0.957x | 1.181x |
| corpus_uci_sorted | 1.007x | 0.993x | 1.588x |
| replay_trusted_native | 0.961x | 0.959x | 0.711x |
| replay_checked_native | 1.024x | 1.007x | 1.293x |

Cold first legal move list: 0.008 ms -> 0.008 ms (0.97x).
