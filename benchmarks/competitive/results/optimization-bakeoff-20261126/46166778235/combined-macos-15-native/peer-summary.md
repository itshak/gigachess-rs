| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 4.89x | 1.72x | 1.83x | 2.27x | 2.31x | 30/30 |
| materialize | 1.05x | 1.87x | 1.44x | 1.15x | 2.28x | 1.40x | 29/30 |
| perft_bulk_d4 | 1.02x | 3.93x | 1.43x | 1.17x | 1.85x | 1.77x | 28/30 |
| perft_full_d3 | 1.17x | 1.69x | 1.82x | 1.41x | 2.11x | 2.20x | 30/30 |
| fen_parse | 1.12x | 1.26x | 1.27x | 1.24x | 1.61x | 1.52x | 30/30 |
| fen_write_native_ep | 1.09x | 4.02x | 9.19x | 1.78x | 28.21x | 2.45x | 30/30 |
| snapshot | 1.10x | 1.82x | 1.22x | 2.61x | 1.16x | 0.98x | 27/30 |
| san_parse_all | 1.07x | 1.83x | N/A | 4.07x | N/A | N/A | 12/12 |
| san_render_native | 1.04x | 12.48x | N/A | 2.76x | N/A | N/A | 12/12 |
| apply_children_full | 1.09x | 1.21x | 1.34x | 6.29x | 1.35x | 1.34x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.32x | N/A | N/A | 6/6 |
| startpos | 1.24x | 1.49x | 60.70x | 127.26x | 169.72x | 139.86x | 5/5 |
| chess960_materialize | 0.81x | 1.70x | 1.50x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.66x | 3.12x | 1.43x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.70x | 35.00x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.44x | 1.75x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.88x | 21.79x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 0.84x | 6.04x | 2.16x | 1.31x | 2.45x | 2.75x | 10/10 |
| corpus_materialize | 0.92x | 1.51x | 1.47x | 1.22x | 1.99x | 1.17x | 10/10 |
| corpus_uci_sorted | 0.87x | 1.81x | 3.15x | 2.03x | 2.66x | 1.32x | 10/10 |
| replay_trusted_native | 0.92x | 0.66x | 1.62x | 1.71x | 1.79x | 2.03x | 8/10 |
| replay_checked_native | 0.98x | 2.82x | 1.39x | 9.92x | 8.58x | 11.11x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
