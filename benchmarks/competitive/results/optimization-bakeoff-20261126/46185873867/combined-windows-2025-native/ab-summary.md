| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.000x | 0.957x | 1.527x |
| materialize | 0.982x | 0.937x | 1.179x |
| perft_bulk_d4 | 0.973x | 0.827x | 1.338x |
| perft_full_d3 | 1.272x | 0.988x | 1.681x |
| fen_parse | 1.151x | 0.985x | 1.434x |
| fen_write_native_ep | 0.973x | 0.948x | 1.586x |
| snapshot | 0.906x | 0.581x | 1.416x |
| san_parse_all | 0.946x | 0.882x | 1.953x |
| san_render_native | 0.994x | 0.879x | 4.098x |
| apply_children_full | 0.966x | 0.835x | 1.385x |
| make_unmake_full | 0.997x | 0.826x | 1.372x |
| startpos | 1.025x | 1.025x | 1.024x |
| chess960_materialize | 1.009x | 1.008x | 1.394x |
| chess960_perft_d3 | 1.054x | 1.045x | 1.510x |
| polyglot_key | 1.039x | 1.038x | 37.045x |
| polyglot_recompute | 1.624x | 1.385x | 1.513x |
| repetition_key | 1.032x | 1.018x | 28.125x |
| corpus_count | 1.096x | 1.086x | 1.228x |
| corpus_materialize | 1.017x | 1.017x | 1.052x |
| corpus_uci_sorted | 1.025x | 1.017x | 1.399x |
| replay_trusted_native | 1.085x | 1.084x | 0.756x |
| replay_checked_native | 0.992x | 0.986x | 1.112x |

Cold first legal move list: 0.010 ms -> 0.010 ms (1.00x).
