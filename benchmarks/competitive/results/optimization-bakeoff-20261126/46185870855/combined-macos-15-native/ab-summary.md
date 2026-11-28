| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.976x | 0.704x | 1.431x |
| materialize | 1.034x | 0.896x | 1.188x |
| perft_bulk_d4 | 1.064x | 0.789x | 1.204x |
| perft_full_d3 | 1.147x | 1.032x | 1.446x |
| fen_parse | 0.908x | 0.823x | 1.177x |
| fen_write_native_ep | 0.960x | 0.659x | 1.649x |
| snapshot | 0.962x | 0.886x | 0.975x |
| san_parse_all | 0.989x | 0.752x | 1.846x |
| san_render_native | 0.965x | 0.763x | 2.645x |
| apply_children_full | 0.958x | 0.849x | 1.067x |
| make_unmake_full | 0.952x | 0.830x | 1.301x |
| startpos | 0.976x | 0.976x | 2.029x |
| chess960_materialize | 1.051x | 0.980x | 1.564x |
| chess960_perft_d3 | 1.050x | 0.987x | 1.584x |
| polyglot_key | 0.995x | 0.897x | 39.762x |
| polyglot_recompute | 1.506x | 1.339x | 1.566x |
| repetition_key | 0.961x | 0.919x | 18.958x |
| corpus_count | 1.079x | 1.038x | 1.160x |
| corpus_materialize | 1.056x | 0.859x | 1.158x |
| corpus_uci_sorted | 1.135x | 0.969x | 1.433x |
| replay_trusted_native | 1.065x | 1.053x | 0.744x |
| replay_checked_native | 0.719x | 0.508x | 0.928x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.90x).
