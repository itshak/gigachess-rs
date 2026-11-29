| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.30x | 4.71x | 1.96x | 1.70x | 2.73x | 2.00x | 30/30 |
| materialize | 1.12x | 2.28x | 1.70x | 1.87x | 2.69x | 2.06x | 30/30 |
| perft_bulk_d4 | 1.38x | 4.04x | 1.60x | 1.25x | 2.60x | 1.94x | 29/30 |
| perft_full_d3 | 2.60x | 1.62x | 1.82x | 1.79x | 2.28x | 1.98x | 30/30 |
| fen_parse | 1.10x | 1.53x | 1.44x | 1.09x | 1.64x | 1.17x | 30/30 |
| fen_write_native_ep | 1.60x | 4.47x | 10.32x | 2.15x | 30.12x | 2.51x | 30/30 |
| snapshot | 2.11x | 2.00x | 1.00x | 4.67x | 1.00x | 1.33x | 26/30 |
| san_parse_all | 1.95x | 2.00x | N/A | 4.27x | N/A | N/A | 12/12 |
| san_render_native | 2.02x | 9.33x | N/A | 2.21x | N/A | N/A | 12/12 |
| apply_children_full | 2.02x | 2.06x | 1.30x | 4.01x | 1.31x | 1.60x | 30/30 |
| make_unmake_full | 1.45x | N/A | N/A | 1.08x | N/A | N/A | 5/6 |
| startpos | 183.30x | 1.25x | 98.88x | 165.54x | 235.97x | 179.66x | 5/5 |
| chess960_materialize | 1.27x | 1.86x | 1.70x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.53x | 2.52x | 1.46x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.03x | 38.77x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.65x | 1.63x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.52x | 22.30x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.10x | 6.40x | 2.37x | 1.33x | 2.90x | 2.67x | 10/10 |
| corpus_materialize | 1.03x | 1.49x | 1.38x | 1.14x | 1.79x | 1.22x | 10/10 |
| corpus_uci_sorted | 2.53x | 2.26x | 3.01x | 2.23x | 2.90x | 1.54x | 10/10 |
| replay_trusted_native | 1.84x | 0.80x | 1.39x | 1.42x | 1.99x | 2.29x | 8/10 |
| replay_checked_native | 1.63x | 2.11x | 1.05x | 8.65x | 8.27x | 9.70x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
