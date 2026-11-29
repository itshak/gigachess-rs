| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.44x | 1.69x | 1.82x | 2.20x | 2.20x | 30/30 |
| materialize | 1.01x | 1.97x | 1.55x | 1.35x | 2.17x | 1.50x | 30/30 |
| perft_bulk_d4 | 1.04x | 3.99x | 1.64x | 1.50x | 2.09x | 2.15x | 30/30 |
| perft_full_d3 | 1.12x | 1.65x | 1.79x | 1.49x | 2.20x | 2.07x | 30/30 |
| fen_parse | 1.00x | 1.23x | 1.32x | 1.26x | 1.74x | 1.39x | 30/30 |
| fen_write_native_ep | 1.00x | 4.55x | 9.39x | 1.61x | 29.98x | 2.38x | 30/30 |
| snapshot | 1.01x | 1.16x | 1.01x | 1.49x | 1.00x | 0.94x | 20/30 |
| san_parse_all | 0.99x | 1.81x | N/A | 4.23x | N/A | N/A | 12/12 |
| san_render_native | 0.96x | 11.98x | N/A | 2.58x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 1.21x | 1.43x | 3.92x | 1.18x | 1.17x | 28/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.54x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.28x | 75.84x | 124.29x | 177.35x | 141.71x | 5/5 |
| chess960_materialize | 1.00x | 1.70x | 1.56x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.97x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.02x | 26.03x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.40x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.02x | 19.58x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.11x | 4.88x | 1.90x | 1.50x | 2.21x | 2.43x | 10/10 |
| corpus_materialize | 1.01x | 1.61x | 1.55x | 1.23x | 1.92x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.10x | 2.90x | 2.09x | 2.86x | 1.46x | 10/10 |
| replay_trusted_native | 0.94x | 0.58x | 1.55x | 1.88x | 2.10x | 2.13x | 8/10 |
| replay_checked_native | 0.96x | 2.20x | 1.08x | 7.24x | 6.42x | 8.32x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
