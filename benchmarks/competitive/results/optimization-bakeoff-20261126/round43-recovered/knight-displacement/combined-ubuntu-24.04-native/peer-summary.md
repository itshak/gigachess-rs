| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.93x | 1.76x | 1.71x | 2.62x | 2.12x | 30/30 |
| materialize | 1.01x | 1.96x | 1.68x | 1.27x | 2.26x | 1.55x | 30/30 |
| perft_bulk_d4 | 1.06x | 4.21x | 1.68x | 1.44x | 2.54x | 2.10x | 30/30 |
| perft_full_d3 | 1.20x | 1.61x | 1.83x | 1.59x | 2.33x | 2.29x | 30/30 |
| fen_parse | 1.00x | 1.18x | 1.24x | 1.02x | 1.94x | 1.22x | 28/30 |
| fen_write_native_ep | 1.00x | 4.03x | 9.09x | 1.72x | 27.72x | 2.06x | 30/30 |
| snapshot | 1.00x | 1.97x | 1.25x | 3.75x | 1.25x | 1.25x | 30/30 |
| san_parse_all | 1.00x | 2.12x | N/A | 4.38x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 10.36x | N/A | 2.16x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.32x | 1.34x | 4.67x | 1.50x | 1.64x | 30/30 |
| make_unmake_full | 0.97x | N/A | N/A | 1.25x | N/A | N/A | 6/6 |
| startpos | 1.01x | 1.25x | 78.18x | 133.96x | 225.50x | 153.09x | 5/5 |
| chess960_materialize | 1.01x | 1.66x | 1.46x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.98x | 2.78x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 27.88x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.29x | 1.33x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 20.69x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 5.75x | 1.95x | 1.45x | 2.81x | 2.56x | 10/10 |
| corpus_materialize | 1.00x | 1.57x | 1.52x | 1.17x | 1.99x | 1.35x | 10/10 |
| corpus_uci_sorted | 0.98x | 2.39x | 3.15x | 2.41x | 3.03x | 1.71x | 10/10 |
| replay_trusted_native | 0.86x | 0.79x | 1.40x | 1.68x | 2.21x | 2.53x | 8/10 |
| replay_checked_native | 0.96x | 2.30x | 1.03x | 7.89x | 7.73x | 9.16x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
