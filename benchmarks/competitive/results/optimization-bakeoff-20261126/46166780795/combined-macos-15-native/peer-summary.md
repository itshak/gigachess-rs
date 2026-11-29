| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.07x | 5.18x | 1.84x | 1.93x | 2.59x | 2.22x | 30/30 |
| materialize | 0.91x | 1.92x | 1.36x | 1.06x | 2.05x | 1.36x | 26/30 |
| perft_bulk_d4 | 1.07x | 4.42x | 1.61x | 1.33x | 2.08x | 2.00x | 30/30 |
| perft_full_d3 | 1.15x | 1.79x | 1.99x | 1.49x | 2.17x | 2.35x | 30/30 |
| fen_parse | 1.08x | 1.24x | 1.43x | 1.27x | 1.57x | 1.43x | 30/30 |
| fen_write_native_ep | 1.01x | 4.23x | 8.87x | 1.72x | 27.55x | 2.20x | 30/30 |
| snapshot | 1.03x | 1.65x | 1.13x | 2.39x | 1.16x | 0.97x | 27/30 |
| san_parse_all | 1.01x | 1.79x | N/A | 3.62x | N/A | N/A | 12/12 |
| san_render_native | 1.19x | 13.66x | N/A | 3.13x | N/A | N/A | 12/12 |
| apply_children_full | 1.02x | 1.19x | 1.23x | 5.61x | 1.19x | 1.27x | 29/30 |
| make_unmake_full | 0.94x | N/A | N/A | 1.26x | N/A | N/A | 5/6 |
| startpos | 1.03x | 1.19x | 75.57x | 147.21x | 171.12x | 165.83x | 5/5 |
| chess960_materialize | 0.97x | 1.97x | 1.53x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.95x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.93x | 35.45x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.49x | 1.57x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.04x | 21.78x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.15x | 6.16x | 2.02x | 1.64x | 2.53x | 2.79x | 10/10 |
| corpus_materialize | 1.21x | 1.56x | 1.43x | 1.20x | 1.97x | 1.36x | 10/10 |
| corpus_uci_sorted | 0.97x | 1.74x | 2.46x | 1.89x | 2.24x | 1.25x | 10/10 |
| replay_trusted_native | 1.18x | 0.68x | 1.88x | 1.71x | 1.91x | 1.88x | 8/10 |
| replay_checked_native | 1.04x | 2.65x | 1.27x | 9.75x | 8.40x | 10.22x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
