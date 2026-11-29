| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 5.08x | 1.74x | 1.75x | 2.63x | 2.05x | 30/30 |
| materialize | 0.99x | 2.01x | 1.66x | 1.29x | 2.34x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.36x | 1.67x | 1.51x | 2.56x | 2.04x | 30/30 |
| perft_full_d3 | 1.07x | 1.48x | 1.62x | 1.43x | 2.09x | 1.92x | 30/30 |
| fen_parse | 0.95x | 1.38x | 1.40x | 1.16x | 2.03x | 1.25x | 30/30 |
| fen_write_native_ep | 0.97x | 3.97x | 9.82x | 1.67x | 27.70x | 2.14x | 30/30 |
| snapshot | 0.85x | 1.55x | 1.37x | 2.14x | 1.66x | 0.99x | 27/30 |
| san_parse_all | 0.94x | 2.00x | N/A | 4.19x | N/A | N/A | 12/12 |
| san_render_native | 1.02x | 10.97x | N/A | 2.24x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 2.27x | 1.29x | 4.58x | 1.44x | 1.56x | 30/30 |
| make_unmake_full | 1.01x | N/A | N/A | 1.28x | N/A | N/A | 6/6 |
| startpos | 0.86x | 1.14x | 67.51x | 125.57x | 190.39x | 131.41x | 5/5 |
| chess960_materialize | 0.97x | 1.64x | 1.48x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.85x | 1.47x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.83x | 24.86x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.29x | 1.34x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.97x | 20.33x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 6.11x | 1.98x | 1.54x | 2.96x | 2.53x | 10/10 |
| corpus_materialize | 0.99x | 1.66x | 1.58x | 1.22x | 2.07x | 1.37x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.45x | 3.22x | 2.45x | 3.19x | 1.75x | 10/10 |
| replay_trusted_native | 0.96x | 0.87x | 1.57x | 1.88x | 2.50x | 2.83x | 9/10 |
| replay_checked_native | 0.89x | 2.25x | 0.98x | 7.72x | 7.45x | 8.61x | 8/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
