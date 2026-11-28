| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.71x | 1.97x | 1.72x | 2.60x | 2.00x | 30/30 |
| materialize | 1.01x | 2.29x | 1.70x | 1.78x | 2.79x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.00x | 1.60x | 1.25x | 2.44x | 1.95x | 29/30 |
| perft_full_d3 | 1.16x | 1.57x | 1.77x | 1.74x | 2.24x | 1.90x | 30/30 |
| fen_parse | 1.02x | 1.42x | 1.40x | 1.17x | 1.59x | 1.25x | 30/30 |
| fen_write_native_ep | 1.02x | 4.66x | 10.41x | 1.92x | 30.81x | 2.59x | 30/30 |
| snapshot | 0.99x | 1.99x | 1.00x | 4.62x | 0.99x | 1.33x | 21/30 |
| san_parse_all | 1.16x | 1.97x | N/A | 4.44x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.09x | N/A | 2.15x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.16x | 1.34x | 4.07x | 1.35x | 1.66x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.20x | N/A | N/A | 6/6 |
| startpos | 1.11x | 1.25x | 98.40x | 185.52x | 229.12x | 192.92x | 5/5 |
| chess960_materialize | 1.00x | 1.74x | 1.65x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.55x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 39.81x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.67x | 1.65x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.99x | 19.21x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.15x | 5.93x | 2.19x | 1.23x | 2.71x | 2.43x | 10/10 |
| corpus_materialize | 1.01x | 1.45x | 1.32x | 1.09x | 1.79x | 1.18x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.28x | 3.04x | 2.28x | 2.96x | 1.57x | 10/10 |
| replay_trusted_native | 1.01x | 0.89x | 1.51x | 1.57x | 2.20x | 2.53x | 9/10 |
| replay_checked_native | 0.99x | 2.14x | 1.12x | 8.97x | 8.86x | 10.21x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
