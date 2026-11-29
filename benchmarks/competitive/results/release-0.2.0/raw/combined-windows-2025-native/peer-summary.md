| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.27x | 5.15x | 1.83x | 1.80x | 2.55x | 2.22x | 30/30 |
| materialize | 1.12x | 2.07x | 1.44x | 1.31x | 2.46x | 1.66x | 30/30 |
| perft_bulk_d4 | 1.43x | 4.25x | 1.71x | 1.47x | 2.42x | 2.18x | 30/30 |
| perft_full_d3 | 2.53x | 1.68x | 1.76x | 1.54x | 2.30x | 2.25x | 30/30 |
| fen_parse | 1.06x | 1.20x | 1.37x | 1.24x | 2.11x | 1.43x | 30/30 |
| fen_write_native_ep | 1.53x | 4.34x | 8.23x | 1.57x | 31.25x | 1.92x | 30/30 |
| snapshot | 1.62x | 2.41x | 1.01x | 4.28x | 1.01x | 1.00x | 28/30 |
| san_parse_all | 2.07x | 1.97x | N/A | 5.43x | N/A | N/A | 12/12 |
| san_render_native | 1.99x | 11.43x | N/A | 3.86x | N/A | N/A | 12/12 |
| apply_children_full | 2.10x | 2.37x | 1.45x | 9.99x | 1.59x | 1.73x | 30/30 |
| make_unmake_full | 1.46x | N/A | N/A | 1.33x | N/A | N/A | 6/6 |
| startpos | 135.52x | 1.28x | 87.19x | 153.96x | 248.48x | 183.30x | 5/5 |
| chess960_materialize | 1.33x | 1.71x | 1.44x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.59x | 3.05x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.93x | 26.08x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.28x | 1.33x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.40x | 20.11x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.17x | 5.81x | 2.00x | 1.46x | 2.67x | 2.57x | 10/10 |
| corpus_materialize | 1.04x | 1.59x | 1.28x | 1.17x | 2.04x | 1.40x | 10/10 |
| corpus_uci_sorted | 1.89x | 1.77x | 2.21x | 1.80x | 2.18x | 1.40x | 10/10 |
| replay_trusted_native | 2.09x | 0.78x | 1.44x | 1.91x | 2.41x | 2.76x | 9/10 |
| replay_checked_native | 1.74x | 2.31x | 1.00x | 7.68x | 7.76x | 9.43x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
