| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.29x | 1.85x | 1.56x | 2.42x | 1.93x | 30/30 |
| materialize | 1.06x | 2.15x | 1.67x | 1.71x | 2.59x | 1.94x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.13x | 1.60x | 1.22x | 2.41x | 1.93x | 29/30 |
| perft_full_d3 | 1.02x | 2.20x | 1.58x | 1.56x | 2.11x | 1.73x | 30/30 |
| fen_parse | 0.99x | 1.41x | 1.34x | 1.15x | 1.46x | 1.25x | 30/30 |
| fen_write_native_ep | 0.91x | 4.26x | 9.11x | 1.75x | 27.13x | 2.31x | 30/30 |
| snapshot | 0.61x | 1.50x | 0.93x | 2.65x | 0.93x | 1.00x | 16/30 |
| san_parse_all | 0.99x | 1.88x | N/A | 4.22x | N/A | N/A | 12/12 |
| san_render_native | 1.02x | 9.14x | N/A | 2.14x | N/A | N/A | 12/12 |
| apply_children_full | 0.94x | 2.35x | 1.60x | 4.00x | 1.80x | 1.87x | 30/30 |
| make_unmake_full | 0.90x | N/A | N/A | 1.08x | N/A | N/A | 5/6 |
| startpos | 0.99x | 1.26x | 78.06x | 149.64x | 175.93x | 158.18x | 5/5 |
| chess960_materialize | 0.94x | 1.74x | 1.71x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.98x | 2.44x | 1.48x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.94x | 36.05x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.54x | 1.55x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 19.07x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.18x | 6.15x | 2.33x | 1.28x | 2.86x | 2.62x | 10/10 |
| corpus_materialize | 1.01x | 1.39x | 1.31x | 1.08x | 1.70x | 1.19x | 10/10 |
| corpus_uci_sorted | 1.02x | 2.27x | 2.99x | 2.26x | 2.96x | 1.57x | 10/10 |
| replay_trusted_native | 0.96x | 0.83x | 1.51x | 1.50x | 2.10x | 2.49x | 9/10 |
| replay_checked_native | 0.90x | 1.95x | 1.07x | 8.32x | 7.92x | 9.51x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
