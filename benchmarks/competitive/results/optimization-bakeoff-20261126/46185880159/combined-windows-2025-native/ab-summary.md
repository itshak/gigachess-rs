| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.018x | 0.975x | 1.560x |
| materialize | 1.023x | 1.004x | 1.153x |
| perft_bulk_d4 | 1.030x | 0.994x | 1.456x |
| perft_full_d3 | 1.282x | 1.059x | 1.646x |
| fen_parse | 0.994x | 0.893x | 1.325x |
| fen_write_native_ep | 1.024x | 1.001x | 1.638x |
| snapshot | 1.024x | 0.991x | 1.137x |
| san_parse_all | 0.983x | 0.974x | 1.971x |
| san_render_native | 1.012x | 0.960x | 3.318x |
| apply_children_full | 0.907x | 0.832x | 1.199x |
| make_unmake_full | 0.915x | 0.838x | 1.180x |
| startpos | 1.000x | 1.000x | 0.999x |
| chess960_materialize | 1.019x | 1.012x | 1.343x |
| chess960_perft_d3 | 1.003x | 1.003x | 1.607x |
| polyglot_key | 1.001x | 0.997x | 20.054x |
| polyglot_recompute | 1.258x | 1.090x | 1.201x |
| repetition_key | 1.009x | 0.995x | 18.773x |
| corpus_count | 1.070x | 1.044x | 1.408x |
| corpus_materialize | 1.019x | 1.009x | 1.199x |
| corpus_uci_sorted | 1.033x | 1.011x | 1.507x |
| replay_trusted_native | 1.035x | 0.986x | 1.106x |
| replay_checked_native | 0.955x | 0.936x | 1.040x |

Cold first legal move list: 0.016 ms -> 0.015 ms (1.09x).
