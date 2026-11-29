| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.03x | 5.17x | 1.70x | 1.77x | 2.29x | 2.09x | 30/30 |
| materialize | 0.96x | 2.01x | 1.46x | 1.12x | 2.25x | 1.34x | 28/30 |
| perft_bulk_d4 | 1.14x | 4.26x | 1.56x | 1.31x | 2.02x | 1.97x | 30/30 |
| perft_full_d3 | 1.19x | 1.72x | 1.94x | 1.48x | 2.16x | 2.15x | 30/30 |
| fen_parse | 1.03x | 1.24x | 1.36x | 1.29x | 1.61x | 1.39x | 30/30 |
| fen_write_native_ep | 1.02x | 4.33x | 8.83x | 1.70x | 26.84x | 2.13x | 30/30 |
| snapshot | 1.00x | 1.60x | 1.07x | 2.34x | 1.07x | 0.98x | 25/30 |
| san_parse_all | 1.09x | 1.75x | N/A | 3.65x | N/A | N/A | 12/12 |
| san_render_native | 1.03x | 12.48x | N/A | 2.88x | N/A | N/A | 12/12 |
| apply_children_full | 1.09x | 1.17x | 1.28x | 6.05x | 1.23x | 1.34x | 30/30 |
| make_unmake_full | 1.10x | N/A | N/A | 1.33x | N/A | N/A | 6/6 |
| startpos | 0.99x | 1.20x | 69.13x | 137.25x | 160.62x | 131.17x | 5/5 |
| chess960_materialize | 0.94x | 1.78x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.95x | 3.34x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.93x | 36.56x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.42x | 1.63x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.86x | 20.86x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 0.89x | 6.64x | 2.06x | 1.12x | 2.33x | 2.61x | 10/10 |
| corpus_materialize | 0.95x | 1.48x | 1.26x | 1.05x | 1.72x | 1.16x | 9/10 |
| corpus_uci_sorted | 0.96x | 1.83x | 2.57x | 2.00x | 2.58x | 1.42x | 10/10 |
| replay_trusted_native | 0.90x | 0.65x | 1.68x | 1.61x | 1.81x | 1.87x | 8/10 |
| replay_checked_native | 0.88x | 2.71x | 1.21x | 9.91x | 8.45x | 10.38x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
