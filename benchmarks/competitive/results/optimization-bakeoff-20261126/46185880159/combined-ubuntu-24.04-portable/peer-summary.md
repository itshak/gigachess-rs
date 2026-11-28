| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.34x | 1.72x | 1.56x | 2.19x | 1.56x | 30/30 |
| materialize | 1.00x | 2.44x | 1.96x | 1.35x | 2.54x | 1.72x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.23x | 1.73x | 1.36x | 2.17x | 1.85x | 30/30 |
| perft_full_d3 | 1.23x | 1.77x | 2.08x | 1.61x | 2.45x | 2.28x | 30/30 |
| fen_parse | 0.83x | 1.29x | 1.26x | 1.08x | 1.80x | 1.09x | 30/30 |
| fen_write_native_ep | 1.01x | 2.61x | 9.27x | 1.71x | 25.86x | 2.10x | 30/30 |
| snapshot | 1.00x | 1.62x | 1.23x | 2.89x | 1.13x | 1.00x | 25/30 |
| san_parse_all | 0.99x | 2.18x | N/A | 3.80x | N/A | N/A | 12/12 |
| san_render_native | 0.97x | 10.17x | N/A | 2.17x | N/A | N/A | 12/12 |
| apply_children_full | 0.88x | 2.05x | 1.31x | 4.79x | 1.25x | 1.29x | 30/30 |
| make_unmake_full | 0.94x | N/A | N/A | 1.31x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.33x | 73.25x | 115.15x | 176.67x | 110.51x | 5/5 |
| chess960_materialize | 1.01x | 1.86x | 1.60x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.45x | 1.58x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 22.02x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.20x | 1.18x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 20.06x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.08x | 3.42x | 1.91x | 1.33x | 2.07x | 2.00x | 10/10 |
| corpus_materialize | 1.02x | 2.06x | 1.87x | 1.36x | 3.04x | 1.71x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.06x | 2.96x | 2.23x | 2.82x | 1.60x | 10/10 |
| replay_trusted_native | 0.93x | 1.01x | 2.00x | 2.19x | 3.19x | 2.96x | 9/10 |
| replay_checked_native | 0.97x | 2.50x | 1.10x | 5.96x | 6.89x | 7.69x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
