| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.17x | 4.81x | 1.70x | 1.80x | 2.25x | 2.05x | 29/30 |
| materialize | 1.15x | 1.95x | 1.55x | 1.18x | 2.46x | 1.40x | 30/30 |
| perft_bulk_d4 | 1.13x | 4.37x | 1.64x | 1.36x | 1.97x | 1.96x | 30/30 |
| perft_full_d3 | 1.19x | 1.74x | 1.87x | 1.48x | 2.26x | 2.30x | 30/30 |
| fen_parse | 0.96x | 1.25x | 1.35x | 1.39x | 1.64x | 1.41x | 30/30 |
| fen_write_native_ep | 0.98x | 4.23x | 8.88x | 1.75x | 26.65x | 2.23x | 30/30 |
| snapshot | 0.97x | 1.62x | 1.09x | 2.55x | 1.14x | 1.03x | 25/30 |
| san_parse_all | 0.95x | 1.87x | N/A | 3.95x | N/A | N/A | 12/12 |
| san_render_native | 1.12x | 12.81x | N/A | 2.85x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 1.09x | 1.17x | 6.19x | 1.24x | 1.32x | 26/30 |
| make_unmake_full | 0.81x | N/A | N/A | 1.18x | N/A | N/A | 5/6 |
| startpos | 1.12x | 1.35x | 92.58x | 142.86x | 233.26x | 177.61x | 5/5 |
| chess960_materialize | 1.09x | 1.95x | 1.92x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.84x | 3.11x | 1.60x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.84x | 35.71x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.49x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.90x | 21.11x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 0.95x | 6.75x | 2.11x | 1.29x | 2.38x | 2.60x | 10/10 |
| corpus_materialize | 0.86x | 1.72x | 1.47x | 1.22x | 1.98x | 1.25x | 10/10 |
| corpus_uci_sorted | 1.10x | 1.90x | 2.48x | 1.98x | 2.46x | 1.34x | 10/10 |
| replay_trusted_native | 1.00x | 0.65x | 1.76x | 1.61x | 2.02x | 1.60x | 8/10 |
| replay_checked_native | 1.07x | 2.49x | 1.25x | 9.57x | 8.34x | 11.83x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
