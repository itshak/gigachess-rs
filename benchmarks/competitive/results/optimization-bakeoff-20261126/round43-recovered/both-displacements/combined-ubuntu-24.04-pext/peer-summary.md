| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 4.69x | 1.96x | 1.70x | 2.68x | 2.00x | 30/30 |
| materialize | 0.91x | 2.07x | 1.49x | 1.73x | 2.42x | 1.89x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.03x | 1.60x | 1.26x | 2.49x | 1.96x | 29/30 |
| perft_full_d3 | 1.16x | 1.58x | 1.81x | 1.76x | 2.34x | 1.98x | 30/30 |
| fen_parse | 0.97x | 1.37x | 1.36x | 1.14x | 1.57x | 1.24x | 30/30 |
| fen_write_native_ep | 0.99x | 4.73x | 10.32x | 1.96x | 29.93x | 2.39x | 30/30 |
| snapshot | 1.00x | 1.67x | 1.33x | 3.99x | 1.33x | 1.33x | 30/30 |
| san_parse_all | 0.92x | 1.74x | N/A | 3.98x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 8.94x | N/A | 2.14x | N/A | N/A | 12/12 |
| apply_children_full | 0.94x | 2.01x | 1.29x | 3.80x | 1.24x | 1.60x | 30/30 |
| make_unmake_full | 0.92x | N/A | N/A | 1.08x | N/A | N/A | 5/6 |
| startpos | 0.91x | 1.00x | 78.89x | 137.98x | 186.60x | 158.61x | 4/5 |
| chess960_materialize | 0.93x | 1.65x | 1.52x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.54x | 1.47x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.04x | 37.11x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.59x | 1.64x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.05x | 22.37x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 6.02x | 2.25x | 1.24x | 2.83x | 2.48x | 10/10 |
| corpus_materialize | 1.00x | 1.40x | 1.29x | 1.07x | 1.75x | 1.17x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.28x | 3.11x | 2.24x | 3.04x | 1.54x | 10/10 |
| replay_trusted_native | 0.93x | 0.82x | 1.40x | 1.45x | 2.00x | 2.34x | 8/10 |
| replay_checked_native | 0.96x | 2.10x | 1.08x | 8.71x | 8.79x | 9.89x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
