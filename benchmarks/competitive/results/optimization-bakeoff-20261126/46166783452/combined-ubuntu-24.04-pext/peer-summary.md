| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.74x | 1.96x | 1.71x | 2.63x | 2.01x | 30/30 |
| materialize | 1.02x | 2.33x | 1.72x | 1.79x | 2.72x | 1.92x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.08x | 1.61x | 1.27x | 2.49x | 1.98x | 29/30 |
| perft_full_d3 | 1.23x | 1.68x | 1.90x | 1.89x | 2.46x | 2.06x | 30/30 |
| fen_parse | 1.01x | 1.41x | 1.41x | 1.09x | 1.61x | 1.14x | 30/30 |
| fen_write_native_ep | 1.00x | 4.57x | 10.45x | 2.16x | 30.85x | 2.68x | 30/30 |
| snapshot | 0.99x | 1.83x | 1.15x | 4.32x | 1.15x | 1.33x | 30/30 |
| san_parse_all | 1.11x | 1.91x | N/A | 4.35x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.12x | N/A | 2.16x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 2.07x | 1.32x | 3.93x | 1.31x | 1.64x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.15x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.11x | 87.76x | 148.07x | 206.32x | 160.95x | 5/5 |
| chess960_materialize | 1.00x | 1.78x | 1.70x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.55x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.97x | 38.30x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.65x | 1.61x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.97x | 18.80x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.22x | 6.30x | 2.34x | 1.31x | 2.86x | 2.60x | 10/10 |
| corpus_materialize | 1.00x | 1.44x | 1.32x | 1.09x | 1.73x | 1.19x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.29x | 3.06x | 2.28x | 2.97x | 1.56x | 10/10 |
| replay_trusted_native | 1.03x | 0.91x | 1.56x | 1.58x | 2.26x | 2.57x | 9/10 |
| replay_checked_native | 0.98x | 2.14x | 1.12x | 9.00x | 8.74x | 10.31x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
