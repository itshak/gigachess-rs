| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.011x | 0.982x | 1.569x |
| materialize | 1.017x | 1.000x | 1.339x |
| perft_bulk_d4 | 1.040x | 1.019x | 1.450x |
| perft_full_d3 | 1.121x | 1.005x | 1.498x |
| fen_parse | 1.016x | 0.941x | 1.231x |
| fen_write_native_ep | 1.001x | 0.999x | 1.570x |
| snapshot | 1.010x | 1.004x | 0.946x |
| san_parse_all | 1.005x | 0.995x | 1.819x |
| san_render_native | 0.989x | 0.971x | 2.647x |
| apply_children_full | 0.997x | 0.964x | 1.160x |
| make_unmake_full | 0.999x | 0.976x | 1.556x |
| startpos | 1.000x | 1.000x | 1.301x |
| chess960_materialize | 1.007x | 1.005x | 1.509x |
| chess960_perft_d3 | 1.017x | 1.005x | 1.520x |
| polyglot_key | 0.984x | 0.968x | 24.651x |
| polyglot_recompute | 1.362x | 1.273x | 1.474x |
| repetition_key | 0.981x | 0.963x | 18.768x |
| corpus_count | 1.094x | 1.074x | 1.475x |
| corpus_materialize | 1.003x | 0.996x | 1.221x |
| corpus_uci_sorted | 1.004x | 0.998x | 1.470x |
| replay_trusted_native | 1.017x | 1.010x | 0.642x |
| replay_checked_native | 1.003x | 0.992x | 1.142x |

Cold first legal move list: 0.006 ms -> 0.006 ms (1.04x).
