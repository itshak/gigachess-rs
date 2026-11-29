| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 4.48x | 1.93x | 1.62x | 2.49x | 1.99x | 30/30 |
| materialize | 1.01x | 2.23x | 1.77x | 1.72x | 2.74x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.95x | 1.63x | 1.24x | 2.43x | 1.96x | 29/30 |
| perft_full_d3 | 1.17x | 1.57x | 1.87x | 1.75x | 2.30x | 2.00x | 30/30 |
| fen_parse | 0.98x | 1.37x | 1.55x | 1.16x | 1.42x | 1.12x | 30/30 |
| fen_write_native_ep | 0.97x | 4.51x | 9.81x | 1.84x | 27.14x | 2.44x | 30/30 |
| snapshot | 1.00x | 1.82x | 1.15x | 4.31x | 1.16x | 1.33x | 30/30 |
| san_parse_all | 1.02x | 1.93x | N/A | 4.28x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 9.06x | N/A | 2.12x | N/A | N/A | 12/12 |
| apply_children_full | 0.92x | 1.96x | 1.24x | 3.73x | 1.25x | 1.55x | 30/30 |
| make_unmake_full | 0.90x | N/A | N/A | 1.08x | N/A | N/A | 4/6 |
| startpos | 1.00x | 1.13x | 88.25x | 170.89x | 189.81x | 156.26x | 5/5 |
| chess960_materialize | 0.94x | 1.66x | 1.61x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.52x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 40.83x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.62x | 1.67x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.15x | 22.99x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.24x | 6.49x | 2.44x | 1.35x | 3.00x | 2.76x | 10/10 |
| corpus_materialize | 1.01x | 1.39x | 1.29x | 1.06x | 1.71x | 1.16x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.22x | 2.96x | 2.24x | 2.81x | 1.54x | 10/10 |
| replay_trusted_native | 1.01x | 0.90x | 1.61x | 1.57x | 2.17x | 2.55x | 9/10 |
| replay_checked_native | 0.95x | 2.10x | 1.16x | 8.64x | 8.47x | 9.92x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
