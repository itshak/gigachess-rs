| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.03x | 4.97x | 1.77x | 1.71x | 2.61x | 2.17x | 30/30 |
| materialize | 1.03x | 2.05x | 1.38x | 1.25x | 2.45x | 1.58x | 30/30 |
| perft_bulk_d4 | 1.14x | 4.28x | 1.76x | 1.45x | 2.44x | 2.14x | 30/30 |
| perft_full_d3 | 1.24x | 1.73x | 1.84x | 1.65x | 2.44x | 2.31x | 30/30 |
| fen_parse | 0.98x | 1.37x | 1.38x | 1.40x | 2.33x | 1.47x | 30/30 |
| fen_write_native_ep | 0.99x | 3.83x | 8.26x | 1.52x | 29.85x | 1.90x | 30/30 |
| snapshot | 1.03x | 1.95x | 1.00x | 3.95x | 1.00x | 1.04x | 23/30 |
| san_parse_all | 1.04x | 2.15x | N/A | 5.71x | N/A | N/A | 12/12 |
| san_render_native | 1.03x | 11.11x | N/A | 3.90x | N/A | N/A | 12/12 |
| apply_children_full | 1.05x | 2.37x | 1.45x | 9.73x | 1.52x | 1.69x | 30/30 |
| make_unmake_full | 1.03x | N/A | N/A | 1.35x | N/A | N/A | 6/6 |
| startpos | 1.24x | 1.25x | 84.11x | 158.58x | 236.16x | 173.68x | 5/5 |
| chess960_materialize | 1.00x | 1.58x | 1.32x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.92x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.92x | 27.07x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.32x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.90x | 20.14x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 5.82x | 1.91x | 1.47x | 2.63x | 2.59x | 10/10 |
| corpus_materialize | 1.01x | 1.60x | 1.28x | 1.18x | 2.04x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.10x | 1.78x | 2.18x | 1.86x | 2.15x | 1.42x | 10/10 |
| replay_trusted_native | 0.97x | 0.81x | 1.56x | 2.11x | 2.56x | 2.95x | 9/10 |
| replay_checked_native | 1.00x | 2.45x | 1.08x | 8.49x | 8.13x | 9.83x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
