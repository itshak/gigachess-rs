| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.166x | 1.054x | 1.521x |
| materialize | 1.081x | 1.011x | 1.280x |
| perft_bulk_d4 | 1.025x | 0.976x | 1.442x |
| perft_full_d3 | 1.180x | 1.058x | 1.556x |
| fen_parse | 1.026x | 0.880x | 1.138x |
| fen_write_native_ep | 0.941x | 0.736x | 1.517x |
| snapshot | 0.998x | 0.990x | 0.998x |
| san_parse_all | 0.949x | 0.903x | 1.941x |
| san_render_native | 1.008x | 0.952x | 4.026x |
| apply_children_full | 0.998x | 0.918x | 1.430x |
| make_unmake_full | 0.933x | 0.867x | 1.313x |
| startpos | 0.991x | 0.991x | 1.289x |
| chess960_materialize | 1.012x | 0.987x | 1.375x |
| chess960_perft_d3 | 0.925x | 0.868x | 1.459x |
| polyglot_key | 1.056x | 1.045x | 29.493x |
| polyglot_recompute | 1.267x | 1.188x | 1.326x |
| repetition_key | 1.101x | 0.995x | 22.529x |
| corpus_count | 1.075x | 1.065x | 1.531x |
| corpus_materialize | 0.982x | 0.958x | 1.162x |
| corpus_uci_sorted | 0.992x | 0.942x | 1.628x |
| replay_trusted_native | 0.877x | 0.834x | 0.777x |
| replay_checked_native | 0.801x | 0.781x | 0.932x |

Cold first legal move list: 0.015 ms -> 0.018 ms (0.83x).
