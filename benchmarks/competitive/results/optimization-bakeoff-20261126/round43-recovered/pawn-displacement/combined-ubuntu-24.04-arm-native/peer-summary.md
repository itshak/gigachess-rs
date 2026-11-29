| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.48x | 1.69x | 1.82x | 2.20x | 2.20x | 30/30 |
| materialize | 1.01x | 1.98x | 1.56x | 1.35x | 2.19x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.01x | 1.64x | 1.49x | 2.10x | 2.15x | 30/30 |
| perft_full_d3 | 1.11x | 1.65x | 1.79x | 1.48x | 2.18x | 2.08x | 30/30 |
| fen_parse | 1.00x | 1.24x | 1.33x | 1.26x | 1.76x | 1.41x | 30/30 |
| fen_write_native_ep | 1.00x | 4.51x | 9.33x | 1.58x | 30.50x | 2.40x | 30/30 |
| snapshot | 1.00x | 1.06x | 1.00x | 1.45x | 1.00x | 0.96x | 15/30 |
| san_parse_all | 0.99x | 1.81x | N/A | 4.17x | N/A | N/A | 12/12 |
| san_render_native | 0.97x | 12.01x | N/A | 2.60x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 1.21x | 1.44x | 3.90x | 1.16x | 1.16x | 29/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.56x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.33x | 76.46x | 125.31x | 176.53x | 142.29x | 5/5 |
| chess960_materialize | 1.00x | 1.71x | 1.60x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.97x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 25.66x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.36x | 1.48x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.98x | 19.17x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.78x | 1.85x | 1.50x | 2.18x | 2.39x | 10/10 |
| corpus_materialize | 1.01x | 1.60x | 1.55x | 1.23x | 1.91x | 1.39x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.10x | 2.89x | 2.09x | 2.84x | 1.46x | 10/10 |
| replay_trusted_native | 0.93x | 0.58x | 1.53x | 1.85x | 2.07x | 2.11x | 8/10 |
| replay_checked_native | 0.97x | 2.21x | 1.09x | 7.26x | 6.58x | 8.49x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
