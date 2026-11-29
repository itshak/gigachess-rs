| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.32x | 1.71x | 1.56x | 2.16x | 1.61x | 30/30 |
| materialize | 1.02x | 2.31x | 1.86x | 1.37x | 2.44x | 1.75x | 30/30 |
| perft_bulk_d4 | 1.08x | 3.23x | 1.72x | 1.36x | 2.17x | 1.85x | 30/30 |
| perft_full_d3 | 1.24x | 1.76x | 2.07x | 1.62x | 2.47x | 2.29x | 30/30 |
| fen_parse | 0.89x | 1.47x | 1.34x | 1.11x | 1.75x | 1.18x | 30/30 |
| fen_write_native_ep | 1.00x | 2.68x | 9.42x | 1.72x | 26.31x | 1.98x | 30/30 |
| snapshot | 1.00x | 1.76x | 1.64x | 2.89x | 1.14x | 1.13x | 30/30 |
| san_parse_all | 1.02x | 2.23x | N/A | 3.93x | N/A | N/A | 12/12 |
| san_render_native | 1.02x | 11.02x | N/A | 2.32x | N/A | N/A | 12/12 |
| apply_children_full | 0.92x | 2.17x | 1.37x | 5.22x | 1.33x | 1.34x | 30/30 |
| make_unmake_full | 0.97x | N/A | N/A | 1.35x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.33x | 72.75x | 109.68x | 159.26x | 108.28x | 5/5 |
| chess960_materialize | 1.00x | 1.96x | 1.67x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.52x | 1.59x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 21.76x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.23x | 1.20x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 20.17x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.08x | 3.44x | 1.91x | 1.33x | 2.07x | 1.99x | 10/10 |
| corpus_materialize | 1.00x | 2.05x | 1.83x | 1.34x | 3.00x | 1.71x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.07x | 3.00x | 2.27x | 2.84x | 1.61x | 10/10 |
| replay_trusted_native | 0.97x | 1.04x | 2.08x | 2.27x | 3.33x | 3.01x | 10/10 |
| replay_checked_native | 1.00x | 2.58x | 1.15x | 6.26x | 7.01x | 8.07x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
