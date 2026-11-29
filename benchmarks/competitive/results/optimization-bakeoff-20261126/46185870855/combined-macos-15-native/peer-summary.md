| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.98x | 4.70x | 1.60x | 1.77x | 2.17x | 2.01x | 30/30 |
| materialize | 1.03x | 2.15x | 1.52x | 1.22x | 2.44x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.98x | 1.54x | 1.21x | 2.01x | 1.75x | 29/30 |
| perft_full_d3 | 1.15x | 1.90x | 2.00x | 1.45x | 2.42x | 2.21x | 30/30 |
| fen_parse | 0.91x | 1.27x | 1.31x | 1.29x | 1.63x | 1.33x | 30/30 |
| fen_write_native_ep | 0.96x | 4.18x | 8.68x | 1.65x | 26.09x | 2.20x | 30/30 |
| snapshot | 0.96x | 1.71x | 1.12x | 2.32x | 1.15x | 0.98x | 24/30 |
| san_parse_all | 0.99x | 1.86x | N/A | 3.60x | N/A | N/A | 12/12 |
| san_render_native | 0.96x | 11.88x | N/A | 2.64x | N/A | N/A | 12/12 |
| apply_children_full | 0.96x | 1.08x | 1.22x | 5.76x | 1.20x | 1.34x | 28/30 |
| make_unmake_full | 0.95x | N/A | N/A | 1.30x | N/A | N/A | 6/6 |
| startpos | 0.98x | 2.03x | 80.41x | 177.32x | 282.81x | 150.92x | 5/5 |
| chess960_materialize | 1.05x | 1.76x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.05x | 3.18x | 1.58x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 39.76x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.51x | 1.57x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.96x | 18.96x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.08x | 6.94x | 2.04x | 1.16x | 2.39x | 2.56x | 9/10 |
| corpus_materialize | 1.06x | 1.39x | 1.31x | 1.17x | 1.96x | 1.27x | 10/10 |
| corpus_uci_sorted | 1.13x | 2.04x | 2.63x | 1.91x | 2.74x | 1.43x | 10/10 |
| replay_trusted_native | 1.07x | 0.74x | 1.95x | 2.38x | 2.07x | 2.32x | 8/10 |
| replay_checked_native | 0.72x | 2.24x | 0.93x | 7.43x | 6.81x | 7.97x | 8/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
