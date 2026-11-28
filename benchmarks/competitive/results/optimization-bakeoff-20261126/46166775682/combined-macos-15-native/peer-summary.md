| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.94x | 5.13x | 1.69x | 1.73x | 2.27x | 2.03x | 30/30 |
| materialize | 0.94x | 1.99x | 1.53x | 1.17x | 2.40x | 1.43x | 29/30 |
| perft_bulk_d4 | 1.00x | 4.20x | 1.55x | 1.34x | 2.02x | 2.00x | 29/30 |
| perft_full_d3 | 1.09x | 1.62x | 1.96x | 1.46x | 2.15x | 2.22x | 30/30 |
| fen_parse | 1.02x | 1.31x | 1.47x | 1.54x | 1.90x | 1.47x | 30/30 |
| fen_write_native_ep | 0.93x | 4.09x | 8.62x | 1.70x | 26.48x | 2.09x | 30/30 |
| snapshot | 0.86x | 1.67x | 1.02x | 2.35x | 1.07x | 0.95x | 22/30 |
| san_parse_all | 1.02x | 1.75x | N/A | 3.87x | N/A | N/A | 12/12 |
| san_render_native | 0.93x | 12.70x | N/A | 2.69x | N/A | N/A | 12/12 |
| apply_children_full | 0.96x | 1.13x | 1.24x | 5.50x | 1.14x | 1.29x | 27/30 |
| make_unmake_full | 0.94x | N/A | N/A | 1.27x | N/A | N/A | 6/6 |
| startpos | 1.02x | 1.30x | 68.45x | 139.04x | 160.91x | 137.04x | 5/5 |
| chess960_materialize | 0.98x | 1.88x | 1.43x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 3.64x | 1.66x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.05x | 40.53x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.53x | 1.61x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.02x | 19.96x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.28x | 6.82x | 2.36x | 1.45x | 2.59x | 2.88x | 10/10 |
| corpus_materialize | 1.10x | 1.49x | 1.36x | 1.10x | 1.94x | 1.21x | 10/10 |
| corpus_uci_sorted | 1.18x | 1.86x | 2.73x | 1.84x | 2.49x | 1.35x | 10/10 |
| replay_trusted_native | 1.10x | 0.69x | 1.91x | 1.80x | 1.90x | 1.88x | 8/10 |
| replay_checked_native | 1.08x | 2.46x | 1.18x | 8.62x | 7.71x | 10.25x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
