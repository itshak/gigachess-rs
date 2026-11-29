| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.57x | 1.88x | 1.67x | 2.34x | 2.00x | 30/30 |
| materialize | 0.97x | 2.03x | 1.52x | 1.65x | 2.35x | 1.61x | 30/30 |
| perft_bulk_d4 | 1.07x | 4.07x | 1.61x | 1.25x | 2.29x | 1.97x | 29/30 |
| perft_full_d3 | 1.26x | 1.72x | 2.08x | 1.91x | 2.49x | 2.09x | 30/30 |
| fen_parse | 1.03x | 1.29x | 1.59x | 1.11x | 1.52x | 1.37x | 30/30 |
| fen_write_native_ep | 0.97x | 4.88x | 10.14x | 2.12x | 29.61x | 2.64x | 30/30 |
| snapshot | 1.00x | 1.67x | 1.33x | 4.01x | 1.33x | 1.33x | 30/30 |
| san_parse_all | 1.08x | 1.79x | N/A | 4.17x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.28x | N/A | 2.10x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.11x | 1.38x | 4.14x | 1.33x | 1.72x | 30/30 |
| make_unmake_full | 1.01x | N/A | N/A | 1.19x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.00x | 83.47x | 132.50x | 173.18x | 158.73x | 4/5 |
| chess960_materialize | 1.00x | 1.63x | 1.44x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.03x | 2.58x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 39.34x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.65x | 1.58x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.09x | 27.13x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.22x | 5.76x | 2.23x | 1.16x | 2.58x | 2.44x | 10/10 |
| corpus_materialize | 1.00x | 1.41x | 1.28x | 1.07x | 1.71x | 1.16x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.32x | 2.95x | 2.20x | 2.83x | 1.57x | 10/10 |
| replay_trusted_native | 1.03x | 0.88x | 1.60x | 1.53x | 2.15x | 2.46x | 9/10 |
| replay_checked_native | 1.00x | 2.29x | 1.18x | 9.16x | 8.98x | 10.31x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
