| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.012x | 0.987x | 1.568x |
| materialize | 1.012x | 0.998x | 1.336x |
| perft_bulk_d4 | 1.042x | 1.024x | 1.457x |
| perft_full_d3 | 1.119x | 1.001x | 1.493x |
| fen_parse | 1.002x | 0.918x | 1.224x |
| fen_write_native_ep | 0.999x | 0.996x | 1.612x |
| snapshot | 1.012x | 1.009x | 0.938x |
| san_parse_all | 0.990x | 0.982x | 1.794x |
| san_render_native | 0.964x | 0.928x | 2.582x |
| apply_children_full | 0.976x | 0.868x | 1.128x |
| make_unmake_full | 0.986x | 0.972x | 1.540x |
| startpos | 0.999x | 0.999x | 1.275x |
| chess960_materialize | 0.998x | 0.993x | 1.486x |
| chess960_perft_d3 | 1.001x | 0.989x | 1.511x |
| polyglot_key | 1.025x | 1.005x | 26.028x |
| polyglot_recompute | 1.301x | 1.206x | 1.404x |
| repetition_key | 1.017x | 1.000x | 19.582x |
| corpus_count | 1.113x | 1.090x | 1.503x |
| corpus_materialize | 1.013x | 1.003x | 1.227x |
| corpus_uci_sorted | 0.999x | 0.996x | 1.456x |
| replay_trusted_native | 0.945x | 0.942x | 0.582x |
| replay_checked_native | 0.960x | 0.955x | 1.076x |

Cold first legal move list: 0.007 ms -> 0.007 ms (1.07x).
