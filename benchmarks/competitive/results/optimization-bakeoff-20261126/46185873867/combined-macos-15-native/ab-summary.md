| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.979x | 0.582x | 1.468x |
| materialize | 1.016x | 0.835x | 1.192x |
| perft_bulk_d4 | 1.026x | 0.774x | 1.250x |
| perft_full_d3 | 1.000x | 0.797x | 1.311x |
| fen_parse | 0.969x | 0.703x | 1.252x |
| fen_write_native_ep | 1.008x | 0.868x | 1.742x |
| snapshot | 1.016x | 0.757x | 0.949x |
| san_parse_all | 0.952x | 0.744x | 1.643x |
| san_render_native | 0.981x | 0.857x | 2.743x |
| apply_children_full | 1.038x | 0.922x | 1.177x |
| make_unmake_full | 0.908x | 0.820x | 1.330x |
| startpos | 1.267x | 1.267x | 1.182x |
| chess960_materialize | 0.970x | 0.848x | 1.617x |
| chess960_perft_d3 | 0.904x | 0.733x | 1.596x |
| polyglot_key | 0.975x | 0.882x | 36.763x |
| polyglot_recompute | 1.481x | 1.273x | 1.568x |
| repetition_key | 0.983x | 0.949x | 19.753x |
| corpus_count | 1.243x | 1.105x | 1.327x |
| corpus_materialize | 1.108x | 0.982x | 1.263x |
| corpus_uci_sorted | 1.031x | 1.029x | 1.514x |
| replay_trusted_native | 1.060x | 1.031x | 0.617x |
| replay_checked_native | 1.041x | 0.995x | 1.319x |

Cold first legal move list: 0.002 ms -> 0.003 ms (0.84x).
