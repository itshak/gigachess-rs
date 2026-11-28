| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.45x | 1.69x | 1.82x | 2.20x | 2.19x | 30/30 |
| materialize | 1.00x | 1.96x | 1.57x | 1.37x | 2.18x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.03x | 1.63x | 1.49x | 2.09x | 2.15x | 30/30 |
| perft_full_d3 | 1.13x | 1.68x | 1.82x | 1.52x | 2.24x | 2.11x | 30/30 |
| fen_parse | 1.02x | 1.27x | 1.34x | 1.28x | 1.77x | 1.42x | 30/30 |
| fen_write_native_ep | 0.99x | 4.48x | 9.31x | 1.56x | 29.93x | 2.39x | 30/30 |
| snapshot | 1.02x | 1.17x | 1.01x | 1.57x | 1.00x | 0.94x | 23/30 |
| san_parse_all | 1.00x | 1.84x | N/A | 4.26x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 12.46x | N/A | 2.69x | N/A | N/A | 12/12 |
| apply_children_full | 1.01x | 1.25x | 1.47x | 4.02x | 1.22x | 1.20x | 30/30 |
| make_unmake_full | 1.01x | N/A | N/A | 1.57x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.26x | 76.73x | 127.91x | 168.55x | 134.88x | 5/5 |
| chess960_materialize | 1.00x | 1.71x | 1.58x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.03x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 24.91x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.37x | 1.48x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.98x | 18.76x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.82x | 1.85x | 1.48x | 2.16x | 2.39x | 10/10 |
| corpus_materialize | 1.00x | 1.61x | 1.53x | 1.23x | 1.92x | 1.39x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.08x | 2.91x | 2.06x | 2.83x | 1.44x | 10/10 |
| replay_trusted_native | 1.04x | 0.65x | 1.71x | 2.09x | 2.33x | 2.37x | 8/10 |
| replay_checked_native | 1.02x | 2.37x | 1.16x | 7.79x | 6.99x | 9.02x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
