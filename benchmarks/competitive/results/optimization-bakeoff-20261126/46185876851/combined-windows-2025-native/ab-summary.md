| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.997x | 0.922x | 1.542x |
| materialize | 1.003x | 0.972x | 1.147x |
| perft_bulk_d4 | 1.020x | 1.002x | 1.478x |
| perft_full_d3 | 1.277x | 1.042x | 1.640x |
| fen_parse | 1.015x | 0.935x | 1.356x |
| fen_write_native_ep | 1.003x | 0.927x | 1.582x |
| snapshot | 0.992x | 0.984x | 1.103x |
| san_parse_all | 1.003x | 0.949x | 1.967x |
| san_render_native | 1.013x | 0.974x | 3.290x |
| apply_children_full | 0.969x | 0.927x | 1.269x |
| make_unmake_full | 0.991x | 0.914x | 1.276x |
| startpos | 1.013x | 1.013x | 1.008x |
| chess960_materialize | 0.994x | 0.970x | 1.334x |
| chess960_perft_d3 | 0.982x | 0.937x | 1.577x |
| polyglot_key | 0.980x | 0.961x | 20.065x |
| polyglot_recompute | 1.241x | 1.055x | 1.212x |
| repetition_key | 0.994x | 0.992x | 19.719x |
| corpus_count | 0.999x | 0.914x | 1.432x |
| corpus_materialize | 0.882x | 0.777x | 1.239x |
| corpus_uci_sorted | 0.992x | 0.986x | 1.498x |
| replay_trusted_native | 1.184x | 1.149x | 1.244x |
| replay_checked_native | 0.944x | 0.928x | 1.024x |

Cold first legal move list: 0.013 ms -> 0.014 ms (0.93x).
