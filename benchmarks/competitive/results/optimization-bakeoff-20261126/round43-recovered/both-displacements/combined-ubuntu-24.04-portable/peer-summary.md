| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.41x | 1.69x | 1.53x | 2.18x | 1.52x | 30/30 |
| materialize | 1.01x | 2.22x | 1.89x | 1.42x | 2.52x | 1.63x | 30/30 |
| perft_bulk_d4 | 1.05x | 3.29x | 1.76x | 1.38x | 2.22x | 1.92x | 30/30 |
| perft_full_d3 | 1.19x | 1.62x | 1.86x | 1.48x | 2.23x | 2.02x | 30/30 |
| fen_parse | 1.10x | 1.54x | 1.49x | 1.14x | 2.18x | 1.32x | 30/30 |
| fen_write_native_ep | 1.00x | 2.87x | 9.53x | 1.74x | 26.88x | 2.02x | 30/30 |
| snapshot | 1.00x | 1.67x | 1.09x | 3.01x | 1.00x | 1.07x | 27/30 |
| san_parse_all | 0.99x | 2.04x | N/A | 4.34x | N/A | N/A | 12/12 |
| san_render_native | 1.02x | 10.67x | N/A | 2.28x | N/A | N/A | 12/12 |
| apply_children_full | 0.87x | 2.01x | 1.36x | 4.07x | 1.25x | 1.20x | 30/30 |
| make_unmake_full | 0.82x | N/A | N/A | 1.13x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.32x | 65.64x | 109.48x | 184.21x | 121.64x | 5/5 |
| chess960_materialize | 0.99x | 1.67x | 1.61x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.03x | 2.36x | 1.56x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.97x | 22.80x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.24x | 1.24x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.96x | 17.79x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.11x | 4.25x | 2.15x | 1.43x | 2.36x | 2.84x | 10/10 |
| corpus_materialize | 1.03x | 1.62x | 1.66x | 1.26x | 2.14x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.23x | 3.22x | 2.46x | 3.08x | 1.81x | 10/10 |
| replay_trusted_native | 0.80x | 0.76x | 1.43x | 1.60x | 2.15x | 1.97x | 8/10 |
| replay_checked_native | 0.94x | 2.15x | 1.07x | 7.93x | 7.61x | 8.53x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
