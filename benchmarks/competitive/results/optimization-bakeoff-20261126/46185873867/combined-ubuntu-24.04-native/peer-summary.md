| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 5.00x | 1.74x | 1.71x | 2.60x | 2.12x | 30/30 |
| materialize | 1.01x | 1.96x | 1.66x | 1.24x | 2.25x | 1.55x | 30/30 |
| perft_bulk_d4 | 1.06x | 4.25x | 1.67x | 1.49x | 2.53x | 2.10x | 30/30 |
| perft_full_d3 | 1.24x | 1.68x | 1.86x | 1.64x | 2.41x | 2.32x | 30/30 |
| fen_parse | 1.12x | 1.41x | 1.46x | 1.26x | 2.20x | 1.30x | 30/30 |
| fen_write_native_ep | 0.99x | 4.09x | 9.29x | 1.75x | 27.77x | 2.18x | 30/30 |
| snapshot | 1.39x | 1.97x | 1.25x | 3.26x | 1.25x | 1.25x | 30/30 |
| san_parse_all | 0.98x | 2.07x | N/A | 4.18x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 10.45x | N/A | 2.19x | N/A | N/A | 12/12 |
| apply_children_full | 1.01x | 2.34x | 1.33x | 4.63x | 1.48x | 1.65x | 30/30 |
| make_unmake_full | 1.06x | N/A | N/A | 1.34x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.25x | 77.78x | 143.60x | 228.10x | 154.05x | 5/5 |
| chess960_materialize | 0.97x | 1.55x | 1.41x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.99x | 2.82x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.02x | 26.39x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.29x | 1.37x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 19.70x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.08x | 5.94x | 1.95x | 1.50x | 2.86x | 2.60x | 10/10 |
| corpus_materialize | 1.01x | 1.59x | 1.54x | 1.18x | 1.99x | 1.38x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.50x | 3.18x | 2.48x | 3.11x | 1.80x | 10/10 |
| replay_trusted_native | 1.00x | 0.90x | 1.60x | 1.97x | 2.64x | 3.26x | 9/10 |
| replay_checked_native | 0.97x | 2.42x | 1.03x | 8.23x | 7.90x | 9.68x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
