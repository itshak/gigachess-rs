| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.950x | 0.883x | 1.469x |
| materialize | 0.976x | 0.940x | 1.137x |
| perft_bulk_d4 | 1.041x | 0.977x | 1.485x |
| perft_full_d3 | 1.167x | 1.093x | 1.476x |
| fen_parse | 0.858x | 0.814x | 1.150x |
| fen_write_native_ep | 0.929x | 0.879x | 1.498x |
| snapshot | 0.662x | 0.659x | 0.999x |
| san_parse_all | 0.923x | 0.895x | 1.828x |
| san_render_native | 1.030x | 0.996x | 3.538x |
| apply_children_full | 1.026x | 0.950x | 1.381x |
| make_unmake_full | 1.025x | 0.980x | 1.322x |
| startpos | 0.750x | 0.750x | 0.874x |
| chess960_materialize | 0.955x | 0.950x | 1.350x |
| chess960_perft_d3 | 0.960x | 0.940x | 1.517x |
| polyglot_key | 1.045x | 1.017x | 20.974x |
| polyglot_recompute | 1.168x | 1.006x | 1.114x |
| repetition_key | 0.964x | 0.916x | 18.197x |
| corpus_count | 1.020x | 0.987x | 1.345x |
| corpus_materialize | 1.046x | 1.020x | 1.207x |
| corpus_uci_sorted | 1.024x | 1.010x | 1.513x |
| replay_trusted_native | 1.088x | 1.050x | 1.115x |
| replay_checked_native | 0.906x | 0.881x | 0.996x |

Cold first legal move list: 0.013 ms -> 0.012 ms (1.11x).
