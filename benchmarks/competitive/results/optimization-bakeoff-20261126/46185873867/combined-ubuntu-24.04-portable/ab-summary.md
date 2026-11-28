| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.056x | 1.001x | 1.343x |
| materialize | 1.071x | 1.024x | 1.800x |
| perft_bulk_d4 | 1.065x | 1.035x | 1.258x |
| perft_full_d3 | 1.154x | 1.030x | 1.538x |
| fen_parse | 0.927x | 0.747x | 1.079x |
| fen_write_native_ep | 0.986x | 0.971x | 1.973x |
| snapshot | 0.995x | 0.991x | 0.998x |
| san_parse_all | 0.994x | 0.967x | 1.905x |
| san_render_native | 0.978x | 0.967x | 2.199x |
| apply_children_full | 1.003x | 0.990x | 1.377x |
| make_unmake_full | 0.958x | 0.932x | 1.199x |
| startpos | 0.997x | 0.997x | 1.360x |
| chess960_materialize | 0.997x | 0.992x | 1.558x |
| chess960_perft_d3 | 1.015x | 1.007x | 1.527x |
| polyglot_key | 1.000x | 0.994x | 40.778x |
| polyglot_recompute | 1.608x | 1.281x | 1.538x |
| repetition_key | 0.877x | 0.733x | 20.131x |
| corpus_count | 1.136x | 1.106x | 1.336x |
| corpus_materialize | 0.995x | 0.983x | 1.131x |
| corpus_uci_sorted | 1.021x | 1.017x | 1.566x |
| replay_trusted_native | 1.023x | 1.000x | 0.926x |
| replay_checked_native | 1.008x | 0.993x | 1.154x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.93x).
