| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.04x | 1.74x | 1.51x | 1.99x | 1.48x | 30/30 |
| materialize | 0.99x | 2.29x | 1.72x | 1.84x | 2.61x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.07x | 3.24x | 1.71x | 1.27x | 2.11x | 1.94x | 30/30 |
| perft_full_d3 | 1.13x | 1.54x | 1.85x | 1.60x | 2.11x | 1.86x | 30/30 |
| fen_parse | 1.07x | 1.51x | 1.45x | 1.14x | 1.56x | 1.18x | 30/30 |
| fen_write_native_ep | 0.99x | 2.91x | 10.11x | 1.86x | 26.32x | 2.56x | 30/30 |
| snapshot | 1.00x | 1.75x | 1.25x | 3.24x | 1.24x | 1.00x | 28/30 |
| san_parse_all | 0.93x | 1.78x | N/A | 4.08x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.39x | N/A | 2.26x | N/A | N/A | 12/12 |
| apply_children_full | 0.93x | 1.96x | 1.36x | 3.88x | 1.24x | 1.45x | 30/30 |
| make_unmake_full | 0.89x | N/A | N/A | 1.12x | N/A | N/A | 6/6 |
| startpos | 1.02x | 1.43x | 56.56x | 109.21x | 131.95x | 107.21x | 5/5 |
| chess960_materialize | 0.96x | 1.74x | 1.73x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.13x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.95x | 39.31x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.61x | 1.54x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.95x | 19.60x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.19x | 4.91x | 2.43x | 1.34x | 2.50x | 3.44x | 10/10 |
| corpus_materialize | 1.01x | 1.53x | 1.43x | 1.15x | 1.83x | 1.25x | 10/10 |
| corpus_uci_sorted | 0.99x | 1.95x | 2.92x | 2.19x | 2.86x | 1.55x | 10/10 |
| replay_trusted_native | 0.92x | 0.83x | 1.54x | 1.51x | 2.06x | 1.87x | 8/10 |
| replay_checked_native | 0.97x | 1.98x | 1.13x | 8.60x | 8.52x | 9.48x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
