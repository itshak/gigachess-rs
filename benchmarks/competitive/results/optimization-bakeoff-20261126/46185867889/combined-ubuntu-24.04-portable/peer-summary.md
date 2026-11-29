| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 3.05x | 1.74x | 1.51x | 2.00x | 1.45x | 30/30 |
| materialize | 1.02x | 2.42x | 1.89x | 1.89x | 2.79x | 2.01x | 30/30 |
| perft_bulk_d4 | 1.07x | 3.21x | 1.71x | 1.27x | 2.09x | 1.89x | 30/30 |
| perft_full_d3 | 1.16x | 1.60x | 1.87x | 1.65x | 2.17x | 1.88x | 30/30 |
| fen_parse | 1.01x | 1.50x | 1.42x | 1.17x | 1.48x | 1.20x | 30/30 |
| fen_write_native_ep | 0.98x | 3.03x | 9.68x | 1.81x | 27.70x | 2.62x | 30/30 |
| snapshot | 1.00x | 1.75x | 1.25x | 3.26x | 1.25x | 1.00x | 28/30 |
| san_parse_all | 0.92x | 1.79x | N/A | 4.13x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.43x | N/A | 2.22x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.25x | 1.45x | 4.46x | 1.40x | 1.56x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.26x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.43x | 62.71x | 109.62x | 123.81x | 100.67x | 5/5 |
| chess960_materialize | 1.04x | 1.81x | 1.83x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.13x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.07x | 42.11x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.61x | 1.61x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.89x | 21.15x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 4.92x | 2.47x | 1.34x | 2.52x | 3.36x | 10/10 |
| corpus_materialize | 1.00x | 1.51x | 1.41x | 1.14x | 1.83x | 1.28x | 10/10 |
| corpus_uci_sorted | 0.99x | 1.95x | 2.95x | 2.18x | 2.87x | 1.53x | 10/10 |
| replay_trusted_native | 0.95x | 0.85x | 1.64x | 1.57x | 2.15x | 1.97x | 9/10 |
| replay_checked_native | 1.01x | 2.02x | 1.18x | 8.88x | 8.89x | 10.03x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
