| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 4.55x | 1.93x | 1.64x | 2.57x | 1.98x | 30/30 |
| materialize | 0.98x | 2.07x | 1.56x | 1.69x | 2.44x | 1.86x | 30/30 |
| perft_bulk_d4 | 1.07x | 4.02x | 1.64x | 1.25x | 2.48x | 1.97x | 29/30 |
| perft_full_d3 | 1.25x | 1.67x | 1.89x | 1.88x | 2.48x | 2.08x | 30/30 |
| fen_parse | 0.94x | 1.32x | 1.31x | 1.02x | 1.50x | 1.08x | 29/30 |
| fen_write_native_ep | 1.00x | 5.03x | 10.66x | 2.16x | 30.13x | 2.68x | 30/30 |
| snapshot | 1.01x | 2.00x | 1.00x | 4.66x | 1.00x | 1.33x | 26/30 |
| san_parse_all | 1.02x | 2.14x | N/A | 4.51x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 9.45x | N/A | 2.10x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.11x | 1.33x | 3.97x | 1.41x | 1.62x | 30/30 |
| make_unmake_full | 0.97x | N/A | N/A | 1.15x | N/A | N/A | 6/6 |
| startpos | 0.88x | 1.00x | 78.02x | 137.46x | 182.81x | 141.13x | 4/5 |
| chess960_materialize | 0.98x | 1.60x | 1.60x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.53x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 39.94x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.62x | 1.66x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.99x | 19.63x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.24x | 6.48x | 2.45x | 1.33x | 2.96x | 2.67x | 10/10 |
| corpus_materialize | 1.01x | 1.40x | 1.31x | 1.07x | 1.69x | 1.18x | 10/10 |
| corpus_uci_sorted | 1.02x | 2.30x | 3.15x | 2.29x | 3.04x | 1.58x | 10/10 |
| replay_trusted_native | 1.03x | 0.91x | 1.55x | 1.57x | 2.30x | 2.59x | 9/10 |
| replay_checked_native | 0.99x | 2.15x | 1.10x | 9.08x | 8.79x | 10.45x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
