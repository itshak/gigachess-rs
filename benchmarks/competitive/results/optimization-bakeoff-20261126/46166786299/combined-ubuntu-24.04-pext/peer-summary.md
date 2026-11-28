| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.44x | 1.85x | 1.64x | 2.53x | 1.94x | 30/30 |
| materialize | 0.98x | 2.19x | 1.68x | 1.76x | 2.62x | 1.88x | 30/30 |
| perft_bulk_d4 | 1.04x | 3.95x | 1.57x | 1.23x | 2.41x | 1.93x | 29/30 |
| perft_full_d3 | 0.98x | 1.35x | 1.52x | 1.45x | 2.07x | 1.63x | 30/30 |
| fen_parse | 1.07x | 1.35x | 1.60x | 1.14x | 1.72x | 1.45x | 30/30 |
| fen_write_native_ep | 0.92x | 5.02x | 10.16x | 2.00x | 29.83x | 2.51x | 30/30 |
| snapshot | 0.75x | 1.49x | 0.76x | 3.50x | 0.75x | 1.00x | 15/30 |
| san_parse_all | 1.06x | 1.74x | N/A | 4.20x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.18x | N/A | 2.15x | N/A | N/A | 12/12 |
| apply_children_full | 0.96x | 2.14x | 1.37x | 3.97x | 1.32x | 1.61x | 30/30 |
| make_unmake_full | 0.95x | N/A | N/A | 1.13x | N/A | N/A | 6/6 |
| startpos | 0.89x | 0.99x | 80.23x | 130.14x | 182.23x | 157.17x | 4/5 |
| chess960_materialize | 0.93x | 1.58x | 1.34x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.98x | 2.48x | 1.47x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 39.36x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.58x | 1.51x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.05x | 26.13x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.41x | 6.63x | 2.57x | 1.33x | 3.11x | 2.83x | 10/10 |
| corpus_materialize | 0.99x | 1.42x | 1.31x | 1.07x | 1.71x | 1.18x | 10/10 |
| corpus_uci_sorted | 0.98x | 2.31x | 3.04x | 2.22x | 2.89x | 1.53x | 10/10 |
| replay_trusted_native | 0.97x | 0.82x | 1.45x | 1.45x | 2.06x | 2.36x | 9/10 |
| replay_checked_native | 0.90x | 1.98x | 1.01x | 8.38x | 8.11x | 9.49x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
