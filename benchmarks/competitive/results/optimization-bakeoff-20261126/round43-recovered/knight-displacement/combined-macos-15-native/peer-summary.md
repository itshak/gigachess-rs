| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.94x | 5.35x | 1.79x | 1.95x | 2.42x | 2.02x | 30/30 |
| materialize | 0.93x | 1.97x | 1.53x | 1.08x | 2.26x | 1.44x | 27/30 |
| perft_bulk_d4 | 1.02x | 4.08x | 1.59x | 1.36x | 2.07x | 1.90x | 30/30 |
| perft_full_d3 | 1.12x | 1.73x | 2.09x | 1.49x | 2.33x | 2.38x | 30/30 |
| fen_parse | 1.04x | 1.35x | 1.41x | 1.47x | 1.73x | 1.51x | 30/30 |
| fen_write_native_ep | 0.97x | 4.25x | 8.18x | 1.68x | 30.19x | 2.10x | 30/30 |
| snapshot | 1.03x | 1.59x | 1.32x | 2.26x | 1.05x | 0.96x | 23/30 |
| san_parse_all | 1.03x | 1.77x | N/A | 3.79x | N/A | N/A | 12/12 |
| san_render_native | 1.08x | 12.40x | N/A | 2.87x | N/A | N/A | 12/12 |
| apply_children_full | 0.94x | 1.13x | 1.16x | 5.46x | 1.15x | 1.25x | 27/30 |
| make_unmake_full | 1.09x | N/A | N/A | 1.41x | N/A | N/A | 6/6 |
| startpos | 1.11x | 1.24x | 74.84x | 166.36x | 200.27x | 158.48x | 5/5 |
| chess960_materialize | 1.09x | 1.55x | 1.50x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.98x | 2.94x | 1.45x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.17x | 40.93x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.88x | 1.59x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.14x | 19.84x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.29x | 6.30x | 2.06x | 1.16x | 2.39x | 2.73x | 9/10 |
| corpus_materialize | 1.08x | 1.60x | 1.40x | 1.03x | 1.92x | 1.12x | 8/10 |
| corpus_uci_sorted | 1.10x | 2.03x | 2.65x | 1.96x | 2.36x | 1.32x | 10/10 |
| replay_trusted_native | 1.31x | 0.67x | 1.58x | 1.55x | 1.84x | 1.71x | 8/10 |
| replay_checked_native | 1.22x | 2.47x | 1.18x | 9.61x | 8.45x | 10.76x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
