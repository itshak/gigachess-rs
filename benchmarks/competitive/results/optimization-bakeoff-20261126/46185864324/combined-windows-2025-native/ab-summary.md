| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.094x | 0.996x | 1.578x |
| materialize | 1.013x | 0.958x | 1.377x |
| perft_bulk_d4 | 1.083x | 1.029x | 1.252x |
| perft_full_d3 | 1.254x | 1.050x | 1.675x |
| fen_parse | 1.270x | 1.192x | 1.371x |
| fen_write_native_ep | 1.040x | 1.005x | 1.703x |
| snapshot | 1.012x | 0.911x | 1.250x |
| san_parse_all | 1.084x | 1.021x | 1.940x |
| san_render_native | 1.059x | 0.998x | 4.130x |
| apply_children_full | 0.987x | 0.963x | 1.235x |
| make_unmake_full | 0.979x | 0.947x | 1.160x |
| startpos | 1.095x | 1.095x | 1.002x |
| chess960_materialize | 1.022x | 0.972x | 1.333x |
| chess960_perft_d3 | 1.058x | 1.029x | 1.482x |
| polyglot_key | 1.001x | 0.970x | 41.580x |
| polyglot_recompute | 1.536x | 1.218x | 1.520x |
| repetition_key | 0.878x | 0.834x | 28.313x |
| corpus_count | 1.195x | 1.139x | 1.209x |
| corpus_materialize | 1.059x | 1.013x | 1.076x |
| corpus_uci_sorted | 0.968x | 0.942x | 1.503x |
| replay_trusted_native | 1.063x | 1.062x | 0.878x |
| replay_checked_native | 1.060x | 1.023x | 1.148x |

Cold first legal move list: 0.017 ms -> 0.020 ms (0.84x).
