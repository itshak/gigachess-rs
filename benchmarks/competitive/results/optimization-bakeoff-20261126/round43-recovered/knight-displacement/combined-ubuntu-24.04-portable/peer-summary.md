| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 3.04x | 1.74x | 1.51x | 2.02x | 1.48x | 30/30 |
| materialize | 0.99x | 2.35x | 1.84x | 1.89x | 2.77x | 1.98x | 30/30 |
| perft_bulk_d4 | 1.07x | 3.24x | 1.71x | 1.27x | 2.13x | 1.94x | 30/30 |
| perft_full_d3 | 1.13x | 1.54x | 1.86x | 1.60x | 2.16x | 1.84x | 30/30 |
| fen_parse | 1.12x | 1.57x | 1.43x | 1.19x | 1.57x | 1.29x | 30/30 |
| fen_write_native_ep | 0.99x | 2.96x | 9.85x | 1.79x | 26.30x | 2.55x | 30/30 |
| snapshot | 1.00x | 1.75x | 1.25x | 3.25x | 1.25x | 1.00x | 26/30 |
| san_parse_all | 0.99x | 1.89x | N/A | 4.36x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.29x | N/A | 2.22x | N/A | N/A | 12/12 |
| apply_children_full | 0.94x | 2.03x | 1.37x | 3.95x | 1.29x | 1.46x | 30/30 |
| make_unmake_full | 0.89x | N/A | N/A | 1.11x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.36x | 61.79x | 104.87x | 130.09x | 113.51x | 5/5 |
| chess960_materialize | 1.01x | 1.75x | 1.70x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.99x | 2.12x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 40.07x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.58x | 1.52x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.08x | 21.96x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.19x | 4.91x | 2.45x | 1.34x | 2.48x | 3.44x | 10/10 |
| corpus_materialize | 0.99x | 1.50x | 1.40x | 1.14x | 1.82x | 1.24x | 10/10 |
| corpus_uci_sorted | 0.99x | 1.97x | 2.95x | 2.20x | 2.83x | 1.54x | 10/10 |
| replay_trusted_native | 0.87x | 0.78x | 1.46x | 1.40x | 1.95x | 1.78x | 7/10 |
| replay_checked_native | 0.96x | 2.00x | 1.13x | 8.44x | 8.39x | 9.43x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
