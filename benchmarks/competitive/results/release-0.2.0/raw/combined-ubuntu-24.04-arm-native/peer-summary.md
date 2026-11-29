| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.46x | 4.45x | 1.70x | 1.82x | 2.21x | 2.20x | 30/30 |
| materialize | 1.18x | 2.02x | 1.59x | 1.42x | 2.24x | 1.54x | 30/30 |
| perft_bulk_d4 | 1.62x | 4.01x | 1.63x | 1.49x | 2.09x | 2.15x | 30/30 |
| perft_full_d3 | 2.45x | 1.65x | 1.79x | 1.49x | 2.18x | 2.07x | 30/30 |
| fen_parse | 1.05x | 1.25x | 1.31x | 1.24x | 1.74x | 1.38x | 30/30 |
| fen_write_native_ep | 1.48x | 4.52x | 9.29x | 1.58x | 29.87x | 2.45x | 30/30 |
| snapshot | 1.19x | 1.08x | 0.97x | 1.45x | 1.00x | 0.96x | 18/30 |
| san_parse_all | 1.96x | 1.83x | N/A | 4.26x | N/A | N/A | 12/12 |
| san_render_native | 2.24x | 12.01x | N/A | 2.60x | N/A | N/A | 12/12 |
| apply_children_full | 1.70x | 1.19x | 1.43x | 3.92x | 1.17x | 1.16x | 28/30 |
| make_unmake_full | 1.76x | N/A | N/A | 1.57x | N/A | N/A | 6/6 |
| startpos | 110.49x | 1.33x | 76.51x | 127.15x | 178.42x | 142.13x | 5/5 |
| chess960_materialize | 1.36x | 1.72x | 1.58x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.80x | 2.96x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.08x | 25.98x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.25x | 1.41x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.37x | 19.28x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.25x | 4.89x | 1.88x | 1.50x | 2.20x | 2.43x | 10/10 |
| corpus_materialize | 1.11x | 1.65x | 1.57x | 1.27x | 1.95x | 1.40x | 10/10 |
| corpus_uci_sorted | 2.59x | 2.12x | 2.91x | 2.09x | 2.90x | 1.47x | 10/10 |
| replay_trusted_native | 2.14x | 0.59x | 1.54x | 1.88x | 2.07x | 2.13x | 8/10 |
| replay_checked_native | 1.75x | 2.18x | 1.07x | 7.25x | 6.42x | 8.25x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
