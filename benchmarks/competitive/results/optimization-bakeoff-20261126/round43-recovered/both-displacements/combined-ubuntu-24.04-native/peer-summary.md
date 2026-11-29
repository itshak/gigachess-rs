| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 5.03x | 1.76x | 1.72x | 2.44x | 2.10x | 30/30 |
| materialize | 0.99x | 2.15x | 1.68x | 1.21x | 2.49x | 1.54x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.40x | 1.67x | 1.33x | 2.54x | 2.40x | 30/30 |
| perft_full_d3 | 1.12x | 1.58x | 1.86x | 1.39x | 2.40x | 2.33x | 30/30 |
| fen_parse | 0.90x | 1.20x | 1.35x | 1.06x | 1.79x | 1.20x | 28/30 |
| fen_write_native_ep | 0.98x | 3.87x | 8.50x | 1.48x | 25.32x | 1.92x | 30/30 |
| snapshot | 0.99x | 2.42x | 1.45x | 4.35x | 1.45x | 1.45x | 30/30 |
| san_parse_all | 0.98x | 1.79x | N/A | 3.83x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 10.84x | N/A | 2.25x | N/A | N/A | 12/12 |
| apply_children_full | 0.93x | 1.79x | 1.32x | 3.85x | 1.29x | 1.80x | 30/30 |
| make_unmake_full | 0.93x | N/A | N/A | 1.14x | N/A | N/A | 5/6 |
| startpos | 0.97x | 1.25x | 83.91x | 135.71x | 216.52x | 148.69x | 5/5 |
| chess960_materialize | 0.94x | 1.74x | 1.54x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.07x | 2.88x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 35.94x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.63x | 1.61x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.03x | 28.38x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 6.27x | 1.90x | 1.26x | 2.41x | 2.31x | 9/10 |
| corpus_materialize | 1.00x | 1.67x | 1.62x | 1.13x | 2.16x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.02x | 2.35x | 2.95x | 2.40x | 2.98x | 1.67x | 10/10 |
| replay_trusted_native | 0.91x | 0.69x | 1.28x | 1.44x | 2.25x | 2.75x | 8/10 |
| replay_checked_native | 0.95x | 2.56x | 1.14x | 8.83x | 8.87x | 11.39x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
