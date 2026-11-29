| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.96x | 5.03x | 1.68x | 1.77x | 2.29x | 2.10x | 30/30 |
| materialize | 0.96x | 2.02x | 1.56x | 1.13x | 2.38x | 1.42x | 29/30 |
| perft_bulk_d4 | 0.97x | 4.32x | 1.56x | 1.30x | 2.06x | 2.04x | 29/30 |
| perft_full_d3 | 1.01x | 1.67x | 1.91x | 1.44x | 2.09x | 2.04x | 30/30 |
| fen_parse | 1.02x | 1.36x | 1.48x | 1.48x | 1.83x | 1.54x | 30/30 |
| fen_write_native_ep | 0.95x | 4.20x | 9.15x | 1.79x | 28.53x | 2.20x | 30/30 |
| snapshot | 1.02x | 1.79x | 1.10x | 2.44x | 1.16x | 1.02x | 27/30 |
| san_parse_all | 0.99x | 1.71x | N/A | 3.65x | N/A | N/A | 12/12 |
| san_render_native | 1.03x | 12.95x | N/A | 2.92x | N/A | N/A | 12/12 |
| apply_children_full | 0.91x | 1.04x | 1.10x | 5.38x | 1.07x | 1.27x | 25/30 |
| make_unmake_full | 0.89x | N/A | N/A | 1.21x | N/A | N/A | 6/6 |
| startpos | 1.03x | 1.17x | 65.32x | 130.36x | 153.73x | 131.42x | 5/5 |
| chess960_materialize | 1.07x | 1.77x | 1.55x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.04x | 3.43x | 1.55x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.11x | 36.16x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.81x | 1.54x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.13x | 21.28x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.17x | 6.16x | 2.17x | 1.22x | 2.39x | 2.74x | 9/10 |
| corpus_materialize | 1.22x | 1.49x | 1.36x | 1.19x | 1.87x | 1.24x | 10/10 |
| corpus_uci_sorted | 1.18x | 1.70x | 2.47x | 1.79x | 2.30x | 1.33x | 10/10 |
| replay_trusted_native | 1.21x | 0.66x | 1.71x | 1.75x | 1.92x | 1.89x | 8/10 |
| replay_checked_native | 1.19x | 2.78x | 1.37x | 10.20x | 9.01x | 10.48x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
