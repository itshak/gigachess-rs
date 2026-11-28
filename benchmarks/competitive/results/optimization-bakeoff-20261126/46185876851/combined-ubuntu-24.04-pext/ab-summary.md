| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.040x | 1.001x | 1.630x |
| materialize | 0.916x | 0.883x | 1.548x |
| perft_bulk_d4 | 1.055x | 1.022x | 1.261x |
| perft_full_d3 | 1.153x | 1.031x | 1.602x |
| fen_parse | 1.010x | 1.000x | 1.155x |
| fen_write_native_ep | 0.961x | 0.940x | 1.810x |
| snapshot | 0.997x | 0.985x | 0.994x |
| san_parse_all | 1.115x | 1.093x | 1.866x |
| san_render_native | 0.985x | 0.973x | 2.160x |
| apply_children_full | 0.971x | 0.895x | 1.301x |
| make_unmake_full | 0.958x | 0.930x | 1.137x |
| startpos | 1.006x | 1.006x | 1.253x |
| chess960_materialize | 0.986x | 0.986x | 1.518x |
| chess960_perft_d3 | 1.000x | 0.971x | 1.491x |
| polyglot_key | 0.952x | 0.906x | 37.898x |
| polyglot_recompute | 1.677x | 1.350x | 1.653x |
| repetition_key | 0.957x | 0.910x | 18.998x |
| corpus_count | 1.152x | 1.127x | 1.229x |
| corpus_materialize | 1.020x | 1.017x | 1.102x |
| corpus_uci_sorted | 1.014x | 1.013x | 1.598x |
| replay_trusted_native | 0.982x | 0.972x | 0.850x |
| replay_checked_native | 0.976x | 0.968x | 1.166x |

Cold first legal move list: 0.006 ms -> 0.006 ms (1.06x).
