| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.46x | 1.69x | 1.82x | 2.20x | 2.20x | 30/30 |
| materialize | 1.01x | 1.97x | 1.60x | 1.35x | 2.17x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.03x | 1.63x | 1.48x | 2.10x | 2.15x | 30/30 |
| perft_full_d3 | 1.13x | 1.67x | 1.81x | 1.51x | 2.22x | 2.10x | 30/30 |
| fen_parse | 1.01x | 1.25x | 1.33x | 1.26x | 1.76x | 1.42x | 30/30 |
| fen_write_native_ep | 1.00x | 4.55x | 9.39x | 1.57x | 30.35x | 2.46x | 30/30 |
| snapshot | 1.01x | 1.09x | 0.97x | 1.47x | 0.97x | 0.95x | 14/30 |
| san_parse_all | 1.00x | 1.84x | N/A | 4.21x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 12.42x | N/A | 2.70x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 1.25x | 1.47x | 4.03x | 1.20x | 1.20x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.55x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.31x | 76.77x | 128.65x | 177.00x | 144.45x | 5/5 |
| chess960_materialize | 1.01x | 1.73x | 1.59x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.04x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 25.68x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.31x | 1.41x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 18.90x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.82x | 1.86x | 1.49x | 2.23x | 2.43x | 10/10 |
| corpus_materialize | 1.01x | 1.61x | 1.54x | 1.24x | 1.94x | 1.41x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.11x | 2.90x | 2.07x | 2.84x | 1.46x | 10/10 |
| replay_trusted_native | 1.02x | 0.64x | 1.73x | 2.05x | 2.30x | 2.34x | 8/10 |
| replay_checked_native | 1.01x | 2.32x | 1.14x | 7.69x | 6.91x | 8.91x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
