| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.75x | 1.96x | 1.71x | 2.58x | 2.00x | 30/30 |
| materialize | 0.99x | 2.12x | 1.56x | 1.76x | 2.44x | 1.84x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.04x | 1.61x | 1.26x | 2.45x | 1.95x | 29/30 |
| perft_full_d3 | 1.16x | 1.56x | 1.82x | 1.76x | 2.24x | 1.91x | 30/30 |
| fen_parse | 0.94x | 1.40x | 1.49x | 1.10x | 1.37x | 1.06x | 29/30 |
| fen_write_native_ep | 1.00x | 4.63x | 10.27x | 2.06x | 28.83x | 2.56x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.01x | 4.68x | 1.01x | 1.34x | 29/30 |
| san_parse_all | 1.05x | 1.79x | N/A | 4.10x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.32x | N/A | 2.11x | N/A | N/A | 12/12 |
| apply_children_full | 0.92x | 2.00x | 1.23x | 3.76x | 1.26x | 1.54x | 30/30 |
| make_unmake_full | 0.91x | N/A | N/A | 1.08x | N/A | N/A | 5/6 |
| startpos | 1.24x | 1.25x | 98.73x | 180.72x | 214.75x | 177.73x | 5/5 |
| chess960_materialize | 0.99x | 1.74x | 1.69x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.53x | 1.48x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.06x | 39.90x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.67x | 1.63x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.99x | 19.20x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.15x | 5.88x | 2.20x | 1.23x | 2.73x | 2.49x | 10/10 |
| corpus_materialize | 1.00x | 1.43x | 1.31x | 1.09x | 1.75x | 1.18x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.28x | 2.95x | 2.23x | 2.90x | 1.56x | 10/10 |
| replay_trusted_native | 0.99x | 0.85x | 1.58x | 1.54x | 2.12x | 2.45x | 9/10 |
| replay_checked_native | 0.94x | 2.07x | 1.12x | 8.78x | 8.36x | 9.85x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
