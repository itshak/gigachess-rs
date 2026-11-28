| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.09x | 4.57x | 1.90x | 1.64x | 2.24x | 2.00x | 30/30 |
| materialize | 1.01x | 2.06x | 1.41x | 1.61x | 2.47x | 1.63x | 30/30 |
| perft_bulk_d4 | 1.08x | 4.05x | 1.64x | 1.25x | 2.24x | 1.97x | 29/30 |
| perft_full_d3 | 1.25x | 1.72x | 1.87x | 1.77x | 2.50x | 1.99x | 30/30 |
| fen_parse | 1.27x | 1.37x | 1.69x | 1.49x | 1.97x | 1.63x | 30/30 |
| fen_write_native_ep | 1.04x | 4.05x | 7.65x | 1.70x | 30.45x | 2.13x | 30/30 |
| snapshot | 1.01x | 2.12x | 1.32x | 5.05x | 1.26x | 1.26x | 30/30 |
| san_parse_all | 1.08x | 1.94x | N/A | 5.39x | N/A | N/A | 12/12 |
| san_render_native | 1.06x | 9.98x | N/A | 4.13x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 2.03x | 1.31x | 10.59x | 1.24x | 1.64x | 30/30 |
| make_unmake_full | 0.98x | N/A | N/A | 1.16x | N/A | N/A | 6/6 |
| startpos | 1.10x | 1.00x | 89.84x | 188.44x | 223.44x | 178.11x | 5/5 |
| chess960_materialize | 1.02x | 1.54x | 1.35x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.06x | 2.60x | 1.48x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 41.58x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.54x | 1.52x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.88x | 28.31x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.19x | 5.62x | 2.29x | 1.21x | 2.49x | 2.42x | 10/10 |
| corpus_materialize | 1.06x | 1.41x | 1.22x | 1.08x | 1.73x | 1.24x | 10/10 |
| corpus_uci_sorted | 0.97x | 1.76x | 2.16x | 1.84x | 2.14x | 1.50x | 10/10 |
| replay_trusted_native | 1.06x | 0.88x | 1.59x | 1.71x | 2.28x | 2.57x | 9/10 |
| replay_checked_native | 1.06x | 2.53x | 1.15x | 9.45x | 8.90x | 10.76x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
