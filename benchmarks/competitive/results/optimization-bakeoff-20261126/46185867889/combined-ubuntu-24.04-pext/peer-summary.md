| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.68x | 1.96x | 1.70x | 2.57x | 1.99x | 30/30 |
| materialize | 1.07x | 2.33x | 1.70x | 1.79x | 2.82x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.05x | 1.62x | 1.26x | 2.47x | 1.97x | 29/30 |
| perft_full_d3 | 1.23x | 1.66x | 1.94x | 1.86x | 2.40x | 2.02x | 30/30 |
| fen_parse | 1.01x | 1.41x | 1.59x | 1.18x | 1.47x | 1.15x | 30/30 |
| fen_write_native_ep | 0.99x | 5.17x | 10.35x | 2.12x | 28.70x | 2.52x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.00x | 4.65x | 1.00x | 1.33x | 26/30 |
| san_parse_all | 1.10x | 1.88x | N/A | 4.30x | N/A | N/A | 12/12 |
| san_render_native | 1.04x | 9.22x | N/A | 2.19x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 2.09x | 1.28x | 3.97x | 1.31x | 1.61x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.15x | N/A | N/A | 6/6 |
| startpos | 1.24x | 1.24x | 97.97x | 188.43x | 206.64x | 170.88x | 5/5 |
| chess960_materialize | 1.14x | 1.79x | 1.68x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.58x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 38.33x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.70x | 1.62x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.15x | 21.92x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.19x | 6.03x | 2.24x | 1.25x | 2.77x | 2.46x | 10/10 |
| corpus_materialize | 1.01x | 1.43x | 1.31x | 1.08x | 1.75x | 1.17x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.37x | 3.02x | 2.26x | 2.95x | 1.58x | 10/10 |
| replay_trusted_native | 1.02x | 0.90x | 1.59x | 1.58x | 2.22x | 2.52x | 9/10 |
| replay_checked_native | 1.00x | 2.23x | 1.15x | 9.01x | 8.72x | 10.22x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
