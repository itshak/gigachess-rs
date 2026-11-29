| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.49x | 1.91x | 1.61x | 2.50x | 1.98x | 30/30 |
| materialize | 1.00x | 2.23x | 1.67x | 1.74x | 2.69x | 1.90x | 30/30 |
| perft_bulk_d4 | 1.05x | 3.94x | 1.61x | 1.24x | 2.42x | 1.95x | 29/30 |
| perft_full_d3 | 1.17x | 1.59x | 1.92x | 1.77x | 2.32x | 2.02x | 30/30 |
| fen_parse | 1.03x | 1.43x | 1.40x | 1.22x | 1.55x | 1.30x | 30/30 |
| fen_write_native_ep | 1.05x | 4.75x | 10.25x | 2.10x | 28.64x | 2.54x | 30/30 |
| snapshot | 1.00x | 1.82x | 1.15x | 4.40x | 1.15x | 1.33x | 30/30 |
| san_parse_all | 1.03x | 1.98x | N/A | 4.61x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.04x | N/A | 2.15x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 2.01x | 1.30x | 3.88x | 1.27x | 1.60x | 30/30 |
| make_unmake_full | 0.95x | N/A | N/A | 1.12x | N/A | N/A | 6/6 |
| startpos | 1.12x | 1.12x | 88.11x | 156.99x | 193.36x | 174.32x | 5/5 |
| chess960_materialize | 1.10x | 1.71x | 1.68x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.50x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.08x | 39.87x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.59x | 1.62x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.25x | 23.44x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.19x | 6.36x | 2.40x | 1.32x | 2.92x | 2.69x | 10/10 |
| corpus_materialize | 0.98x | 1.36x | 1.27x | 1.07x | 1.70x | 1.16x | 10/10 |
| corpus_uci_sorted | 1.02x | 2.25x | 2.89x | 2.24x | 2.88x | 1.58x | 10/10 |
| replay_trusted_native | 0.91x | 0.82x | 1.45x | 1.43x | 1.97x | 2.34x | 8/10 |
| replay_checked_native | 0.95x | 2.13x | 1.09x | 8.77x | 8.44x | 10.04x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
