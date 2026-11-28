| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.02x | 3.24x | 1.66x | 1.52x | 2.08x | 1.47x | 30/30 |
| materialize | 0.97x | 2.13x | 1.89x | 1.34x | 2.48x | 1.69x | 30/30 |
| perft_bulk_d4 | 1.02x | 3.16x | 1.70x | 1.33x | 2.12x | 1.84x | 30/30 |
| perft_full_d3 | 1.06x | 1.46x | 1.68x | 1.36x | 2.02x | 1.83x | 30/30 |
| fen_parse | 0.98x | 1.44x | 1.46x | 1.26x | 2.11x | 1.26x | 30/30 |
| fen_write_native_ep | 0.92x | 2.66x | 9.19x | 1.59x | 26.52x | 1.95x | 30/30 |
| snapshot | 1.01x | 1.73x | 1.23x | 3.07x | 1.04x | 1.08x | 30/30 |
| san_parse_all | 0.93x | 1.90x | N/A | 3.95x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 10.38x | N/A | 2.33x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.30x | 1.58x | 4.61x | 1.43x | 1.48x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.40x | N/A | N/A | 6/6 |
| startpos | 1.09x | 1.42x | 72.51x | 129.36x | 193.84x | 121.08x | 5/5 |
| chess960_materialize | 0.96x | 1.63x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.96x | 2.22x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 24.14x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.15x | 1.17x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.01x | 19.12x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.08x | 4.14x | 2.09x | 1.39x | 2.30x | 2.76x | 10/10 |
| corpus_materialize | 0.99x | 1.61x | 1.63x | 1.19x | 2.11x | 1.39x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.19x | 3.27x | 2.43x | 3.17x | 1.81x | 10/10 |
| replay_trusted_native | 0.93x | 0.80x | 1.68x | 1.85x | 2.45x | 2.27x | 8/10 |
| replay_checked_native | 0.93x | 2.12x | 1.06x | 7.31x | 7.47x | 8.46x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
