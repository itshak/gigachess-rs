| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.07x | 3.31x | 1.71x | 1.48x | 2.07x | 1.54x | 30/30 |
| materialize | 1.03x | 2.35x | 1.82x | 1.33x | 2.65x | 1.66x | 30/30 |
| perft_bulk_d4 | 1.09x | 3.41x | 1.75x | 1.33x | 2.11x | 1.96x | 30/30 |
| perft_full_d3 | 1.24x | 1.81x | 2.19x | 1.64x | 2.44x | 2.20x | 30/30 |
| fen_parse | 0.88x | 1.49x | 1.50x | 1.21x | 1.80x | 1.17x | 30/30 |
| fen_write_native_ep | 1.00x | 2.78x | 8.49x | 1.45x | 24.99x | 1.98x | 30/30 |
| snapshot | 1.00x | 1.54x | 1.16x | 2.65x | 1.15x | 1.00x | 28/30 |
| san_parse_all | 1.01x | 1.75x | N/A | 3.90x | N/A | N/A | 12/12 |
| san_render_native | 1.03x | 10.99x | N/A | 2.37x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 2.21x | 1.48x | 5.96x | 1.30x | 1.33x | 30/30 |
| make_unmake_full | 1.01x | N/A | N/A | 1.30x | N/A | N/A | 6/6 |
| startpos | 1.01x | 1.28x | 58.91x | 88.02x | 116.53x | 80.00x | 5/5 |
| chess960_materialize | 0.93x | 1.63x | 1.50x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.04x | 2.35x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 32.31x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.37x | 1.38x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.84x | 20.86x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.11x | 4.71x | 1.96x | 1.21x | 2.28x | 3.08x | 9/10 |
| corpus_materialize | 0.97x | 1.74x | 1.57x | 1.18x | 2.31x | 1.44x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.01x | 2.79x | 2.28x | 2.78x | 1.59x | 10/10 |
| replay_trusted_native | 0.96x | 0.71x | 1.56x | 1.61x | 2.14x | 1.94x | 8/10 |
| replay_checked_native | 1.02x | 2.28x | 1.29x | 8.81x | 8.70x | 10.48x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
