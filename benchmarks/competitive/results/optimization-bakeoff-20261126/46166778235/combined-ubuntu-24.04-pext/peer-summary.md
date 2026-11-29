| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.88x | 1.97x | 1.70x | 2.63x | 2.01x | 30/30 |
| materialize | 0.94x | 2.15x | 1.66x | 1.78x | 2.63x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.06x | 1.61x | 1.26x | 2.50x | 1.98x | 29/30 |
| perft_full_d3 | 1.23x | 1.69x | 1.92x | 1.87x | 2.45x | 2.36x | 30/30 |
| fen_parse | 1.01x | 1.40x | 1.33x | 1.08x | 1.59x | 1.17x | 30/30 |
| fen_write_native_ep | 0.97x | 4.84x | 9.92x | 2.06x | 28.49x | 2.57x | 30/30 |
| snapshot | 1.00x | 1.83x | 1.15x | 4.32x | 1.16x | 1.33x | 30/30 |
| san_parse_all | 1.12x | 1.91x | N/A | 4.44x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 9.09x | N/A | 2.14x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.14x | 1.35x | 4.34x | 1.35x | 1.95x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.15x | N/A | N/A | 6/6 |
| startpos | 0.91x | 1.12x | 90.59x | 155.13x | 193.05x | 156.49x | 5/5 |
| chess960_materialize | 1.07x | 1.81x | 1.69x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.56x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 39.46x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.67x | 1.62x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.98x | 18.92x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.21x | 6.25x | 2.29x | 1.29x | 2.85x | 2.59x | 10/10 |
| corpus_materialize | 1.00x | 1.44x | 1.32x | 1.10x | 1.75x | 1.18x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.28x | 3.05x | 2.23x | 3.01x | 1.54x | 10/10 |
| replay_trusted_native | 1.01x | 0.89x | 1.58x | 1.56x | 2.21x | 2.52x | 9/10 |
| replay_checked_native | 1.01x | 2.41x | 1.16x | 9.33x | 8.99x | 10.48x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
