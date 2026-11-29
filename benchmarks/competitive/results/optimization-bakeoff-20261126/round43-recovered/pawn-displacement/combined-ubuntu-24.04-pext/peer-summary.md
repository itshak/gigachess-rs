| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 5.20x | 1.79x | 1.82x | 2.87x | 2.08x | 30/30 |
| materialize | 1.01x | 2.22x | 1.77x | 1.20x | 2.28x | 1.50x | 30/30 |
| perft_bulk_d4 | 1.00x | 4.31x | 1.66x | 1.42x | 2.71x | 2.17x | 30/30 |
| perft_full_d3 | 1.30x | 1.96x | 2.03x | 1.56x | 2.98x | 2.33x | 30/30 |
| fen_parse | 1.26x | 1.57x | 1.58x | 1.23x | 1.98x | 1.26x | 30/30 |
| fen_write_native_ep | 0.96x | 3.92x | 9.70x | 1.85x | 27.44x | 2.27x | 30/30 |
| snapshot | 1.90x | 1.91x | 1.25x | 3.83x | 1.25x | 1.25x | 30/30 |
| san_parse_all | 1.00x | 2.25x | N/A | 3.92x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 10.33x | N/A | 2.13x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 1.91x | 1.23x | 4.55x | 1.43x | 1.62x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.19x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.20x | 98.25x | 144.08x | 220.75x | 148.40x | 5/5 |
| chess960_materialize | 0.98x | 1.85x | 1.49x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.99x | 3.11x | 1.58x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 20.42x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.22x | 1.25x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.01x | 18.97x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 4.95x | 1.92x | 1.47x | 2.67x | 2.17x | 10/10 |
| corpus_materialize | 1.00x | 1.96x | 1.79x | 1.28x | 2.96x | 1.55x | 10/10 |
| corpus_uci_sorted | 0.98x | 2.34x | 3.17x | 2.36x | 2.97x | 1.67x | 10/10 |
| replay_trusted_native | 0.95x | 1.12x | 1.99x | 2.23x | 3.72x | 4.37x | 10/10 |
| replay_checked_native | 0.96x | 2.74x | 1.10x | 6.09x | 6.87x | 8.07x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
