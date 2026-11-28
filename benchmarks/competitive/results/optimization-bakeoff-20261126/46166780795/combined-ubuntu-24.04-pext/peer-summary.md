| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.75x | 1.96x | 2.02x | 2.57x | 2.02x | 30/30 |
| materialize | 1.07x | 2.24x | 1.65x | 1.84x | 2.64x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.06x | 4.08x | 1.62x | 1.26x | 2.46x | 2.10x | 29/30 |
| perft_full_d3 | 1.25x | 1.77x | 1.91x | 1.88x | 2.42x | 2.00x | 30/30 |
| fen_parse | 1.02x | 1.38x | 1.60x | 1.10x | 1.51x | 1.17x | 30/30 |
| fen_write_native_ep | 1.00x | 4.48x | 10.09x | 2.16x | 28.27x | 2.70x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.00x | 4.67x | 1.00x | 1.33x | 27/30 |
| san_parse_all | 1.11x | 1.88x | N/A | 4.34x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.22x | N/A | 2.15x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.11x | 1.30x | 4.00x | 1.33x | 1.63x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.15x | N/A | N/A | 6/6 |
| startpos | 1.12x | 1.25x | 99.03x | 162.76x | 220.41x | 182.75x | 5/5 |
| chess960_materialize | 1.02x | 1.76x | 1.73x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.55x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.95x | 37.87x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.69x | 1.63x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.19x | 23.48x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.22x | 6.31x | 2.33x | 1.29x | 2.98x | 2.61x | 10/10 |
| corpus_materialize | 1.01x | 1.44x | 1.30x | 1.08x | 1.76x | 1.20x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.26x | 2.92x | 2.24x | 2.85x | 1.57x | 10/10 |
| replay_trusted_native | 1.00x | 0.88x | 1.59x | 1.52x | 2.15x | 2.48x | 9/10 |
| replay_checked_native | 0.97x | 2.12x | 1.13x | 8.86x | 8.73x | 10.15x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
