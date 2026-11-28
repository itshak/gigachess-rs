| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.87x | 1.75x | 1.70x | 2.60x | 2.10x | 30/30 |
| materialize | 1.01x | 1.94x | 1.66x | 1.25x | 2.29x | 1.52x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.16x | 1.66x | 1.45x | 2.51x | 2.08x | 30/30 |
| perft_full_d3 | 1.23x | 1.65x | 1.87x | 1.63x | 2.39x | 2.41x | 30/30 |
| fen_parse | 1.16x | 1.40x | 1.58x | 1.23x | 2.28x | 1.36x | 30/30 |
| fen_write_native_ep | 1.00x | 4.38x | 10.39x | 1.76x | 29.10x | 2.06x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.25x | 3.62x | 1.25x | 1.25x | 30/30 |
| san_parse_all | 0.99x | 2.09x | N/A | 4.42x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 10.27x | N/A | 2.19x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.27x | 1.30x | 4.59x | 1.44x | 1.59x | 30/30 |
| make_unmake_full | 1.04x | N/A | N/A | 1.33x | N/A | N/A | 6/6 |
| startpos | 0.99x | 1.24x | 77.46x | 143.34x | 235.07x | 152.99x | 5/5 |
| chess960_materialize | 0.98x | 1.56x | 1.43x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.88x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.94x | 26.61x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.29x | 1.36x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 20.79x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 5.76x | 1.91x | 1.44x | 2.84x | 2.59x | 10/10 |
| corpus_materialize | 1.02x | 1.59x | 1.54x | 1.16x | 2.00x | 1.39x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.42x | 3.21x | 2.41x | 3.11x | 1.70x | 10/10 |
| replay_trusted_native | 1.00x | 0.90x | 1.65x | 1.99x | 2.62x | 2.95x | 9/10 |
| replay_checked_native | 0.97x | 2.53x | 1.08x | 8.29x | 8.11x | 9.63x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
