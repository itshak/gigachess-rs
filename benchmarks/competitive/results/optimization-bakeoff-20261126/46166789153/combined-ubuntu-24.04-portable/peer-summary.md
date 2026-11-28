| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.07x | 3.32x | 1.72x | 1.48x | 2.10x | 1.48x | 30/30 |
| materialize | 1.01x | 2.28x | 1.77x | 1.34x | 2.62x | 1.62x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.35x | 1.72x | 1.31x | 2.08x | 1.93x | 30/30 |
| perft_full_d3 | 1.10x | 1.58x | 1.92x | 1.48x | 2.14x | 1.93x | 30/30 |
| fen_parse | 0.95x | 1.61x | 1.57x | 1.22x | 1.94x | 1.28x | 30/30 |
| fen_write_native_ep | 1.04x | 2.76x | 8.49x | 1.52x | 25.53x | 1.99x | 30/30 |
| snapshot | 1.01x | 1.63x | 1.16x | 2.64x | 1.16x | 1.00x | 25/30 |
| san_parse_all | 1.00x | 1.75x | N/A | 3.80x | N/A | N/A | 12/12 |
| san_render_native | 0.96x | 10.55x | N/A | 2.28x | N/A | N/A | 12/12 |
| apply_children_full | 1.05x | 2.33x | 1.56x | 5.51x | 1.36x | 1.40x | 30/30 |
| make_unmake_full | 1.02x | N/A | N/A | 1.32x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.29x | 58.33x | 105.41x | 119.15x | 80.99x | 5/5 |
| chess960_materialize | 0.93x | 1.68x | 1.56x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.99x | 2.29x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 32.22x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.31x | 1.29x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.51x | 12.68x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.66x | 1.94x | 1.17x | 2.05x | 3.04x | 9/10 |
| corpus_materialize | 1.02x | 1.77x | 1.59x | 1.20x | 2.27x | 1.43x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.02x | 2.81x | 2.27x | 2.84x | 1.60x | 10/10 |
| replay_trusted_native | 0.97x | 0.70x | 1.70x | 1.62x | 2.22x | 1.97x | 8/10 |
| replay_checked_native | 0.96x | 2.16x | 1.23x | 8.44x | 8.25x | 9.61x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
