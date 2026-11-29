| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.17x | 5.04x | 1.75x | 1.73x | 2.53x | 2.20x | 30/30 |
| materialize | 1.08x | 2.01x | 1.39x | 1.32x | 2.39x | 1.62x | 30/30 |
| perft_bulk_d4 | 1.03x | 4.26x | 1.70x | 1.44x | 2.40x | 2.14x | 30/30 |
| perft_full_d3 | 1.18x | 1.71x | 1.76x | 1.61x | 2.31x | 2.23x | 30/30 |
| fen_parse | 1.03x | 1.14x | 1.45x | 1.19x | 2.02x | 1.39x | 28/30 |
| fen_write_native_ep | 0.94x | 4.11x | 8.42x | 1.52x | 30.04x | 1.86x | 30/30 |
| snapshot | 1.00x | 2.37x | 1.00x | 3.68x | 1.01x | 1.07x | 24/30 |
| san_parse_all | 0.95x | 1.94x | N/A | 5.44x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 11.66x | N/A | 4.03x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.33x | 1.44x | 9.63x | 1.50x | 1.68x | 30/30 |
| make_unmake_full | 0.93x | N/A | N/A | 1.31x | N/A | N/A | 6/6 |
| startpos | 0.99x | 1.29x | 78.78x | 152.07x | 248.41x | 181.31x | 5/5 |
| chess960_materialize | 1.01x | 1.85x | 1.38x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.93x | 2.88x | 1.46x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.06x | 29.49x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.27x | 1.33x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.10x | 22.53x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 5.90x | 1.99x | 1.53x | 2.71x | 2.62x | 10/10 |
| corpus_materialize | 0.98x | 1.68x | 1.28x | 1.16x | 2.10x | 1.52x | 10/10 |
| corpus_uci_sorted | 0.99x | 1.87x | 2.24x | 1.94x | 2.13x | 1.67x | 10/10 |
| replay_trusted_native | 0.88x | 0.78x | 1.43x | 1.98x | 2.46x | 2.84x | 9/10 |
| replay_checked_native | 0.80x | 2.39x | 0.93x | 7.10x | 6.76x | 8.25x | 8/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
