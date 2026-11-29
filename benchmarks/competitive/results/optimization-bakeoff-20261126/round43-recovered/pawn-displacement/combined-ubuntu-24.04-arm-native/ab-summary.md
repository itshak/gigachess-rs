| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.012x | 0.986x | 1.570x |
| materialize | 1.012x | 1.001x | 1.336x |
| perft_bulk_d4 | 1.045x | 1.026x | 1.454x |
| perft_full_d3 | 1.113x | 0.999x | 1.482x |
| fen_parse | 1.005x | 0.921x | 1.225x |
| fen_write_native_ep | 1.002x | 0.999x | 1.580x |
| snapshot | 0.998x | 0.993x | 0.956x |
| san_parse_all | 0.989x | 0.978x | 1.785x |
| san_render_native | 0.969x | 0.926x | 2.598x |
| apply_children_full | 0.978x | 0.885x | 1.121x |
| make_unmake_full | 0.988x | 0.970x | 1.564x |
| startpos | 0.999x | 0.999x | 1.332x |
| chess960_materialize | 0.998x | 0.998x | 1.493x |
| chess960_perft_d3 | 1.001x | 0.984x | 1.502x |
| polyglot_key | 0.976x | 0.954x | 25.662x |
| polyglot_recompute | 1.362x | 1.269x | 1.479x |
| repetition_key | 0.985x | 0.970x | 19.168x |
| corpus_count | 1.087x | 1.046x | 1.498x |
| corpus_materialize | 1.007x | 1.001x | 1.233x |
| corpus_uci_sorted | 1.004x | 1.001x | 1.462x |
| replay_trusted_native | 0.929x | 0.917x | 0.584x |
| replay_checked_native | 0.974x | 0.969x | 1.093x |

Cold first legal move list: 0.007 ms -> 0.007 ms (1.12x).
