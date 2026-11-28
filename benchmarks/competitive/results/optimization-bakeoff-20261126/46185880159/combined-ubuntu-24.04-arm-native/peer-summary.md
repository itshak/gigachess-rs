| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.43x | 1.69x | 1.84x | 2.20x | 2.19x | 30/30 |
| materialize | 1.02x | 1.98x | 1.55x | 1.36x | 2.18x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.01x | 1.64x | 1.48x | 2.10x | 2.15x | 30/30 |
| perft_full_d3 | 1.13x | 1.66x | 1.80x | 1.50x | 2.21x | 2.09x | 30/30 |
| fen_parse | 1.02x | 1.25x | 1.33x | 1.28x | 1.76x | 1.42x | 30/30 |
| fen_write_native_ep | 1.00x | 4.52x | 9.30x | 1.59x | 30.38x | 2.46x | 30/30 |
| snapshot | 0.99x | 1.10x | 1.01x | 1.47x | 1.02x | 0.95x | 21/30 |
| san_parse_all | 1.00x | 1.86x | N/A | 4.27x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 12.24x | N/A | 2.66x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 1.25x | 1.48x | 4.09x | 1.20x | 1.20x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.53x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.31x | 76.46x | 132.86x | 173.37x | 139.34x | 5/5 |
| chess960_materialize | 1.01x | 1.72x | 1.59x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.99x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 25.44x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.37x | 1.49x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 19.02x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.91x | 1.87x | 1.50x | 2.17x | 2.48x | 10/10 |
| corpus_materialize | 1.00x | 1.64x | 1.54x | 1.23x | 1.91x | 1.41x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.11x | 2.93x | 2.10x | 2.85x | 1.47x | 10/10 |
| replay_trusted_native | 1.05x | 0.66x | 1.76x | 2.10x | 2.33x | 2.40x | 8/10 |
| replay_checked_native | 1.03x | 2.39x | 1.16x | 7.77x | 6.93x | 9.13x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
