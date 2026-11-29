| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.02x | 4.86x | 1.79x | 1.73x | 2.58x | 2.17x | 30/30 |
| materialize | 1.02x | 2.04x | 1.36x | 1.16x | 2.35x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.03x | 4.15x | 1.67x | 1.48x | 2.52x | 2.33x | 30/30 |
| perft_full_d3 | 1.28x | 1.91x | 1.99x | 1.65x | 2.68x | 2.38x | 30/30 |
| fen_parse | 0.99x | 1.36x | 1.43x | 1.38x | 2.08x | 1.44x | 30/30 |
| fen_write_native_ep | 1.02x | 4.01x | 7.61x | 1.64x | 31.74x | 2.03x | 30/30 |
| snapshot | 1.02x | 1.79x | 1.25x | 4.12x | 1.26x | 1.14x | 30/30 |
| san_parse_all | 0.98x | 1.97x | N/A | 4.71x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.20x | N/A | 3.32x | N/A | N/A | 12/12 |
| apply_children_full | 0.91x | 1.77x | 1.20x | 7.58x | 1.40x | 1.58x | 30/30 |
| make_unmake_full | 0.91x | N/A | N/A | 1.18x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.00x | 88.56x | 136.06x | 195.64x | 147.74x | 4/5 |
| chess960_materialize | 1.02x | 1.65x | 1.34x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.94x | 1.61x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 20.05x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.26x | 1.20x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.01x | 18.77x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 5.04x | 1.91x | 1.41x | 2.55x | 2.29x | 10/10 |
| corpus_materialize | 1.02x | 1.94x | 1.41x | 1.20x | 2.87x | 1.53x | 10/10 |
| corpus_uci_sorted | 1.03x | 1.87x | 2.40x | 1.99x | 2.28x | 1.51x | 10/10 |
| replay_trusted_native | 1.03x | 1.11x | 1.92x | 2.38x | 3.85x | 4.78x | 10/10 |
| replay_checked_native | 0.96x | 2.36x | 1.04x | 5.82x | 7.02x | 8.33x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
