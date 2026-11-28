| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.070x | 0.992x | 1.567x |
| materialize | 1.025x | 0.978x | 1.511x |
| perft_bulk_d4 | 1.080x | 1.055x | 1.257x |
| perft_full_d3 | 1.178x | 1.039x | 1.618x |
| fen_parse | 0.916x | 0.880x | 1.069x |
| fen_write_native_ep | 1.001x | 0.982x | 1.930x |
| snapshot | 1.005x | 0.997x | 1.002x |
| san_parse_all | 0.963x | 0.939x | 1.670x |
| san_render_native | 0.968x | 0.962x | 2.089x |
| apply_children_full | 0.999x | 0.981x | 1.396x |
| make_unmake_full | 0.940x | 0.853x | 1.133x |
| startpos | 0.800x | 0.800x | 0.999x |
| chess960_materialize | 1.024x | 1.013x | 1.395x |
| chess960_perft_d3 | 1.005x | 0.976x | 1.524x |
| polyglot_key | 1.063x | 1.001x | 40.083x |
| polyglot_recompute | 1.604x | 1.277x | 1.595x |
| repetition_key | 1.344x | 1.291x | 31.794x |
| corpus_count | 1.248x | 1.125x | 1.147x |
| corpus_materialize | 0.978x | 0.975x | 1.019x |
| corpus_uci_sorted | 0.997x | 0.993x | 1.565x |
| replay_trusted_native | 1.021x | 1.009x | 0.863x |
| replay_checked_native | 0.993x | 0.983x | 1.237x |

Cold first legal move list: 0.008 ms -> 0.008 ms (0.92x).
