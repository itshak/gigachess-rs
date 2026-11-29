| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.96x | 4.21x | 1.61x | 1.73x | 2.09x | 2.08x | 30/30 |
| materialize | 1.00x | 1.94x | 1.52x | 1.35x | 2.14x | 1.48x | 30/30 |
| perft_bulk_d4 | 1.00x | 3.86x | 1.58x | 1.44x | 2.03x | 2.07x | 30/30 |
| perft_full_d3 | 1.02x | 1.50x | 1.63x | 1.38x | 1.97x | 1.89x | 30/30 |
| fen_parse | 0.99x | 1.21x | 1.30x | 1.25x | 1.73x | 1.36x | 30/30 |
| fen_write_native_ep | 0.94x | 4.30x | 8.86x | 1.50x | 28.16x | 2.26x | 30/30 |
| snapshot | 1.08x | 1.25x | 1.02x | 1.57x | 0.96x | 1.01x | 23/30 |
| san_parse_all | 0.98x | 1.80x | N/A | 4.21x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 12.24x | N/A | 2.66x | N/A | N/A | 12/12 |
| apply_children_full | 1.01x | 1.25x | 1.47x | 4.07x | 1.21x | 1.21x | 30/30 |
| make_unmake_full | 0.97x | N/A | N/A | 1.52x | N/A | N/A | 6/6 |
| startpos | 0.81x | 1.00x | 61.98x | 103.84x | 137.69x | 108.07x | 4/5 |
| chess960_materialize | 1.00x | 1.70x | 1.59x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.95x | 2.81x | 1.44x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.02x | 26.13x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.33x | 1.43x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.04x | 20.20x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.04x | 4.59x | 1.79x | 1.43x | 2.08x | 2.29x | 10/10 |
| corpus_materialize | 0.98x | 1.57x | 1.51x | 1.22x | 1.89x | 1.35x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.11x | 2.91x | 2.09x | 2.84x | 1.46x | 10/10 |
| replay_trusted_native | 0.95x | 0.60x | 1.57x | 1.90x | 2.10x | 2.15x | 8/10 |
| replay_checked_native | 0.97x | 2.25x | 1.09x | 7.49x | 6.62x | 8.46x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
