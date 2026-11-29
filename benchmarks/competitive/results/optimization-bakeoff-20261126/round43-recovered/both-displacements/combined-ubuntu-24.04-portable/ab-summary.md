| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.059x | 0.954x | 1.362x |
| materialize | 1.008x | 0.992x | 1.398x |
| perft_bulk_d4 | 1.047x | 1.036x | 1.375x |
| perft_full_d3 | 1.185x | 1.044x | 1.473x |
| fen_parse | 1.097x | 1.022x | 1.139x |
| fen_write_native_ep | 1.004x | 0.985x | 1.743x |
| snapshot | 1.003x | 0.991x | 0.999x |
| san_parse_all | 0.989x | 0.974x | 2.019x |
| san_render_native | 1.023x | 0.959x | 2.278x |
| apply_children_full | 0.871x | 0.796x | 1.184x |
| make_unmake_full | 0.822x | 0.752x | 1.130x |
| startpos | 1.001x | 1.001x | 1.321x |
| chess960_materialize | 0.986x | 0.959x | 1.495x |
| chess960_perft_d3 | 1.031x | 1.010x | 1.564x |
| polyglot_key | 0.971x | 0.944x | 22.800x |
| polyglot_recompute | 1.245x | 1.140x | 1.237x |
| repetition_key | 0.959x | 0.948x | 17.790x |
| corpus_count | 1.107x | 1.103x | 1.434x |
| corpus_materialize | 1.030x | 1.030x | 1.264x |
| corpus_uci_sorted | 1.002x | 1.001x | 1.813x |
| replay_trusted_native | 0.801x | 0.772x | 0.756x |
| replay_checked_native | 0.940x | 0.927x | 1.072x |

Cold first legal move list: 0.009 ms -> 0.009 ms (1.01x).
