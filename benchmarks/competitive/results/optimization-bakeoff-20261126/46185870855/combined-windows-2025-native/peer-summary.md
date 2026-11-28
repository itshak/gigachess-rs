| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.83x | 1.79x | 1.73x | 2.73x | 2.16x | 30/30 |
| materialize | 1.00x | 2.00x | 1.34x | 1.14x | 2.31x | 1.49x | 30/30 |
| perft_bulk_d4 | 1.08x | 4.18x | 1.68x | 1.48x | 2.53x | 2.31x | 30/30 |
| perft_full_d3 | 1.34x | 1.91x | 1.98x | 1.65x | 2.68x | 2.39x | 30/30 |
| fen_parse | 1.13x | 1.51x | 1.59x | 1.51x | 2.64x | 1.67x | 30/30 |
| fen_write_native_ep | 0.99x | 3.91x | 7.61x | 1.61x | 31.59x | 2.03x | 30/30 |
| snapshot | 1.01x | 1.81x | 1.26x | 4.29x | 1.26x | 1.14x | 30/30 |
| san_parse_all | 1.03x | 1.97x | N/A | 4.81x | N/A | N/A | 12/12 |
| san_render_native | 1.03x | 9.47x | N/A | 3.42x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 1.86x | 1.26x | 8.11x | 1.47x | 1.67x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.27x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.00x | 84.64x | 133.02x | 214.73x | 151.43x | 5/5 |
| chess960_materialize | 0.99x | 1.65x | 1.35x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.92x | 1.60x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 20.37x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.25x | 1.20x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.01x | 19.08x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 4.74x | 1.91x | 1.40x | 2.55x | 2.30x | 10/10 |
| corpus_materialize | 1.01x | 1.90x | 1.39x | 1.20x | 2.83x | 1.53x | 10/10 |
| corpus_uci_sorted | 0.97x | 1.85x | 2.33x | 1.93x | 2.24x | 1.48x | 10/10 |
| replay_trusted_native | 1.02x | 1.15x | 1.99x | 2.47x | 4.06x | 4.92x | 10/10 |
| replay_checked_native | 0.98x | 2.41x | 1.05x | 6.61x | 6.95x | 8.17x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
