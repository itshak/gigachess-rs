| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 5.21x | 1.86x | 1.78x | 2.64x | 2.19x | 30/30 |
| materialize | 0.98x | 1.99x | 1.35x | 1.25x | 2.31x | 1.57x | 30/30 |
| perft_bulk_d4 | 0.95x | 3.99x | 1.60x | 1.37x | 2.33x | 2.02x | 29/30 |
| perft_full_d3 | 1.18x | 1.76x | 1.90x | 1.64x | 2.47x | 2.25x | 30/30 |
| fen_parse | 0.92x | 1.39x | 1.37x | 1.37x | 2.26x | 1.41x | 30/30 |
| fen_write_native_ep | 1.05x | 4.09x | 8.16x | 1.56x | 30.68x | 2.00x | 30/30 |
| snapshot | 0.95x | 1.87x | 1.04x | 3.96x | 1.01x | 1.02x | 26/30 |
| san_parse_all | 0.96x | 2.06x | N/A | 5.51x | N/A | N/A | 12/12 |
| san_render_native | 0.95x | 11.42x | N/A | 3.86x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 2.22x | 1.38x | 9.26x | 1.46x | 1.62x | 30/30 |
| make_unmake_full | 0.97x | N/A | N/A | 1.34x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.24x | 78.73x | 154.28x | 233.26x | 169.10x | 5/5 |
| chess960_materialize | 1.02x | 1.64x | 1.37x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.90x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.06x | 29.57x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.33x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.04x | 22.32x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 5.78x | 1.94x | 1.52x | 2.64x | 2.55x | 10/10 |
| corpus_materialize | 1.07x | 1.59x | 1.28x | 1.16x | 2.01x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.14x | 1.76x | 2.19x | 1.86x | 2.13x | 1.40x | 10/10 |
| replay_trusted_native | 1.13x | 0.86x | 1.65x | 2.11x | 2.64x | 3.01x | 9/10 |
| replay_checked_native | 1.07x | 2.29x | 1.03x | 7.87x | 7.75x | 9.18x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
