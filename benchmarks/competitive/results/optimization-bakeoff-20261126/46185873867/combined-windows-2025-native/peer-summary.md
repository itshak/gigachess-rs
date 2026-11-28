| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.00x | 5.20x | 1.77x | 1.66x | 2.53x | 2.17x | 30/30 |
| materialize | 0.98x | 2.11x | 1.38x | 1.21x | 2.40x | 1.49x | 30/30 |
| perft_bulk_d4 | 0.97x | 4.35x | 1.51x | 1.36x | 2.37x | 2.19x | 30/30 |
| perft_full_d3 | 1.27x | 2.50x | 1.97x | 1.68x | 2.70x | 2.71x | 30/30 |
| fen_parse | 1.15x | 1.43x | 1.63x | 1.68x | 2.36x | 1.70x | 30/30 |
| fen_write_native_ep | 0.97x | 3.67x | 7.05x | 1.59x | 31.15x | 2.09x | 30/30 |
| snapshot | 0.91x | 2.59x | 1.52x | 5.02x | 1.48x | 1.42x | 29/30 |
| san_parse_all | 0.95x | 1.95x | N/A | 4.63x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 11.35x | N/A | 4.10x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 1.93x | 1.41x | 9.08x | 1.42x | 1.93x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.37x | N/A | N/A | 6/6 |
| startpos | 1.02x | 1.02x | 72.63x | 138.42x | 187.58x | 143.60x | 5/5 |
| chess960_materialize | 1.01x | 1.73x | 1.39x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.05x | 3.00x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.04x | 37.05x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.62x | 1.51x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.03x | 28.12x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.10x | 6.27x | 1.85x | 1.23x | 2.40x | 2.32x | 9/10 |
| corpus_materialize | 1.02x | 1.62x | 1.23x | 1.05x | 2.16x | 1.31x | 10/10 |
| corpus_uci_sorted | 1.02x | 1.70x | 1.96x | 1.74x | 1.93x | 1.40x | 10/10 |
| replay_trusted_native | 1.08x | 0.76x | 1.51x | 1.81x | 2.83x | 3.39x | 9/10 |
| replay_checked_native | 0.99x | 2.50x | 1.11x | 8.66x | 8.98x | 10.78x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
