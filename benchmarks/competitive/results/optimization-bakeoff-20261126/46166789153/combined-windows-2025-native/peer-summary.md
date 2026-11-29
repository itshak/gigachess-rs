| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.98x | 4.76x | 1.73x | 1.68x | 2.75x | 2.11x | 30/30 |
| materialize | 0.98x | 2.04x | 1.39x | 1.17x | 2.31x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.07x | 4.21x | 1.79x | 1.51x | 2.60x | 2.36x | 30/30 |
| perft_full_d3 | 1.17x | 1.77x | 2.10x | 1.51x | 2.46x | 2.20x | 30/30 |
| fen_parse | 0.87x | 1.21x | 1.30x | 1.25x | 1.79x | 1.26x | 30/30 |
| fen_write_native_ep | 0.99x | 3.92x | 7.90x | 1.58x | 30.95x | 2.00x | 30/30 |
| snapshot | 0.75x | 1.44x | 1.09x | 2.39x | 1.08x | 0.93x | 24/30 |
| san_parse_all | 0.93x | 1.83x | N/A | 4.51x | N/A | N/A | 12/12 |
| san_render_native | 1.02x | 9.97x | N/A | 3.39x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 1.95x | 1.35x | 7.93x | 1.50x | 1.72x | 30/30 |
| make_unmake_full | 1.05x | N/A | N/A | 1.32x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.08x | 76.54x | 142.74x | 195.10x | 147.39x | 5/5 |
| chess960_materialize | 1.02x | 1.68x | 1.36x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.99x | 2.88x | 1.58x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.06x | 21.47x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.21x | 1.14x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.06x | 19.23x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.58x | 1.87x | 1.36x | 2.52x | 2.24x | 10/10 |
| corpus_materialize | 1.00x | 1.80x | 1.41x | 1.20x | 2.88x | 1.52x | 10/10 |
| corpus_uci_sorted | 1.02x | 1.87x | 2.37x | 1.97x | 2.27x | 1.50x | 10/10 |
| replay_trusted_native | 0.85x | 0.96x | 1.68x | 2.05x | 3.27x | 4.28x | 9/10 |
| replay_checked_native | 0.91x | 2.24x | 1.00x | 5.59x | 6.78x | 7.95x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
