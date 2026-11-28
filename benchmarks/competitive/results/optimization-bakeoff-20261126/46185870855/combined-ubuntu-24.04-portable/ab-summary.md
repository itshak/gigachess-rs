| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.055x | 0.998x | 1.404x |
| materialize | 1.044x | 1.014x | 1.367x |
| perft_bulk_d4 | 1.055x | 1.036x | 1.338x |
| perft_full_d3 | 1.241x | 1.046x | 1.599x |
| fen_parse | 0.978x | 0.793x | 1.219x |
| fen_write_native_ep | 1.005x | 0.998x | 1.703x |
| snapshot | 1.000x | 0.998x | 1.128x |
| san_parse_all | 1.006x | 0.995x | 2.115x |
| san_render_native | 0.970x | 0.908x | 2.164x |
| apply_children_full | 0.951x | 0.883x | 1.361x |
| make_unmake_full | 0.969x | 0.919x | 1.325x |
| startpos | 1.000x | 1.000x | 1.334x |
| chess960_materialize | 0.943x | 0.940x | 1.536x |
| chess960_perft_d3 | 0.994x | 0.968x | 1.562x |
| polyglot_key | 0.992x | 0.983x | 21.559x |
| polyglot_recompute | 1.223x | 1.063x | 1.190x |
| repetition_key | 1.002x | 0.987x | 20.153x |
| corpus_count | 1.075x | 1.062x | 1.323x |
| corpus_materialize | 0.998x | 0.994x | 1.358x |
| corpus_uci_sorted | 0.983x | 0.983x | 1.581x |
| replay_trusted_native | 0.970x | 0.960x | 1.034x |
| replay_checked_native | 0.989x | 0.979x | 1.153x |

Cold first legal move list: 0.006 ms -> 0.007 ms (0.94x).
