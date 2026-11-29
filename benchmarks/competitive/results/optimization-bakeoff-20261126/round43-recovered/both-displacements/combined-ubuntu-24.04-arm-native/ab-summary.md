| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.012x | 0.987x | 1.572x |
| materialize | 1.020x | 1.005x | 1.341x |
| perft_bulk_d4 | 1.041x | 1.019x | 1.451x |
| perft_full_d3 | 1.124x | 1.005x | 1.498x |
| fen_parse | 0.998x | 0.921x | 1.217x |
| fen_write_native_ep | 1.000x | 0.999x | 1.579x |
| snapshot | 0.995x | 0.987x | 0.933x |
| san_parse_all | 0.992x | 0.986x | 1.790x |
| san_render_native | 0.969x | 0.927x | 2.582x |
| apply_children_full | 0.970x | 0.866x | 1.125x |
| make_unmake_full | 0.980x | 0.964x | 1.535x |
| startpos | 1.000x | 1.000x | 1.280x |
| chess960_materialize | 1.000x | 0.996x | 1.484x |
| chess960_perft_d3 | 0.997x | 0.980x | 1.495x |
| polyglot_key | 0.997x | 0.993x | 25.687x |
| polyglot_recompute | 1.306x | 1.214x | 1.416x |
| repetition_key | 1.001x | 0.998x | 19.026x |
| corpus_count | 1.110x | 1.083x | 1.511x |
| corpus_materialize | 1.012x | 1.007x | 1.238x |
| corpus_uci_sorted | 1.003x | 1.001x | 1.455x |
| replay_trusted_native | 0.921x | 0.909x | 0.576x |
| replay_checked_native | 0.976x | 0.971x | 1.103x |

Cold first legal move list: 0.007 ms -> 0.006 ms (1.22x).
