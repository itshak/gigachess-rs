| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 4.73x | 1.97x | 1.72x | 2.64x | 2.02x | 30/30 |
| materialize | 1.02x | 2.17x | 1.66x | 1.79x | 2.69x | 1.90x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.08x | 1.62x | 1.28x | 2.49x | 1.99x | 29/30 |
| perft_full_d3 | 1.17x | 1.59x | 1.84x | 1.79x | 2.31x | 1.90x | 30/30 |
| fen_parse | 0.97x | 1.35x | 1.54x | 1.12x | 1.41x | 1.11x | 30/30 |
| fen_write_native_ep | 1.04x | 4.89x | 10.33x | 1.92x | 28.20x | 2.65x | 30/30 |
| snapshot | 1.00x | 1.82x | 1.15x | 4.32x | 1.15x | 1.33x | 30/30 |
| san_parse_all | 1.02x | 1.93x | N/A | 4.34x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 9.04x | N/A | 2.11x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.09x | 1.31x | 3.96x | 1.31x | 1.64x | 30/30 |
| make_unmake_full | 0.95x | N/A | N/A | 1.12x | N/A | N/A | 6/6 |
| startpos | 0.89x | 1.12x | 88.39x | 163.39x | 192.01x | 159.76x | 5/5 |
| chess960_materialize | 0.95x | 1.66x | 1.59x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.52x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.09x | 41.34x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.59x | 1.69x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.90x | 20.29x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.10x | 6.05x | 2.24x | 1.24x | 2.82x | 2.50x | 10/10 |
| corpus_materialize | 1.01x | 1.42x | 1.29x | 1.09x | 1.80x | 1.20x | 10/10 |
| corpus_uci_sorted | 0.98x | 2.26x | 2.94x | 2.20x | 2.87x | 1.57x | 10/10 |
| replay_trusted_native | 0.91x | 0.81x | 1.46x | 1.45x | 1.98x | 2.29x | 8/10 |
| replay_checked_native | 0.96x | 2.07x | 1.12x | 8.72x | 8.66x | 9.98x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
