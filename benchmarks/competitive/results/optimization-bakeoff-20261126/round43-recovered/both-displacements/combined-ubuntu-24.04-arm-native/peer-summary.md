| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.45x | 1.70x | 1.82x | 2.20x | 2.20x | 30/30 |
| materialize | 1.02x | 1.98x | 1.57x | 1.35x | 2.19x | 1.50x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.01x | 1.63x | 1.49x | 2.08x | 2.14x | 30/30 |
| perft_full_d3 | 1.12x | 1.65x | 1.79x | 1.50x | 2.20x | 2.08x | 30/30 |
| fen_parse | 1.00x | 1.23x | 1.32x | 1.25x | 1.74x | 1.39x | 30/30 |
| fen_write_native_ep | 1.00x | 4.49x | 9.47x | 1.58x | 30.07x | 2.39x | 30/30 |
| snapshot | 1.00x | 1.10x | 1.00x | 1.48x | 1.00x | 0.93x | 18/30 |
| san_parse_all | 0.99x | 1.80x | N/A | 4.24x | N/A | N/A | 12/12 |
| san_render_native | 0.97x | 11.99x | N/A | 2.58x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 1.21x | 1.42x | 3.92x | 1.17x | 1.16x | 28/30 |
| make_unmake_full | 0.98x | N/A | N/A | 1.54x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.28x | 76.37x | 128.95x | 172.80x | 138.95x | 5/5 |
| chess960_materialize | 1.00x | 1.69x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.95x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 25.69x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.31x | 1.42x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 19.03x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.11x | 4.88x | 1.88x | 1.51x | 2.19x | 2.44x | 10/10 |
| corpus_materialize | 1.01x | 1.62x | 1.55x | 1.24x | 1.93x | 1.39x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.10x | 2.91x | 2.11x | 2.86x | 1.46x | 10/10 |
| replay_trusted_native | 0.92x | 0.58x | 1.51x | 1.84x | 2.05x | 2.08x | 8/10 |
| replay_checked_native | 0.98x | 2.25x | 1.10x | 7.37x | 6.52x | 8.50x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
