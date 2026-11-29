| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.51x | 5.11x | 1.76x | 1.79x | 2.32x | 2.07x | 30/30 |
| materialize | 1.32x | 2.16x | 1.71x | 1.26x | 2.57x | 1.52x | 30/30 |
| perft_bulk_d4 | 1.37x | 4.62x | 1.67x | 1.34x | 2.04x | 1.95x | 29/30 |
| perft_full_d3 | 2.75x | 1.72x | 1.98x | 1.47x | 2.21x | 2.18x | 30/30 |
| fen_parse | 1.23x | 1.32x | 1.42x | 1.41x | 1.73x | 1.45x | 30/30 |
| fen_write_native_ep | 1.47x | 4.13x | 8.84x | 1.80x | 27.73x | 2.27x | 30/30 |
| snapshot | 1.40x | 1.72x | 1.12x | 2.32x | 1.13x | 0.98x | 26/30 |
| san_parse_all | 1.58x | 1.68x | N/A | 3.88x | N/A | N/A | 12/12 |
| san_render_native | 1.80x | 11.94x | N/A | 2.70x | N/A | N/A | 12/12 |
| apply_children_full | 1.90x | 1.15x | 1.22x | 6.03x | 1.22x | 1.35x | 30/30 |
| make_unmake_full | 1.59x | N/A | N/A | 1.36x | N/A | N/A | 6/6 |
| startpos | 97.45x | 1.18x | 66.43x | 151.13x | 198.02x | 139.34x | 5/5 |
| chess960_materialize | 1.07x | 1.79x | 1.66x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.22x | 3.27x | 1.46x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.08x | 39.60x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.61x | 1.57x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.21x | 21.13x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.16x | 6.28x | 2.03x | 1.18x | 2.25x | 2.60x | 10/10 |
| corpus_materialize | 1.08x | 1.51x | 1.40x | 1.24x | 1.98x | 1.38x | 10/10 |
| corpus_uci_sorted | 2.73x | 1.78x | 2.54x | 1.90x | 2.44x | 1.41x | 10/10 |
| replay_trusted_native | 2.15x | 0.69x | 2.02x | 1.80x | 2.19x | 1.87x | 8/10 |
| replay_checked_native | 1.57x | 2.46x | 1.14x | 8.53x | 7.31x | 9.07x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
