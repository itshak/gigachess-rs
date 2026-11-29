| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.19x | 5.46x | 1.74x | 1.83x | 2.30x | 2.17x | 30/30 |
| materialize | 1.15x | 1.85x | 1.35x | 0.97x | 2.17x | 1.26x | 27/30 |
| perft_bulk_d4 | 1.33x | 4.44x | 1.74x | 1.46x | 2.22x | 2.08x | 30/30 |
| perft_full_d3 | 1.01x | 1.38x | 1.52x | 1.13x | 1.59x | 1.65x | 29/30 |
| fen_parse | 1.02x | 1.16x | 1.26x | 1.30x | 1.55x | 1.31x | 29/30 |
| fen_write_native_ep | 1.16x | 4.22x | 9.25x | 1.70x | 27.63x | 2.14x | 30/30 |
| snapshot | 0.96x | 1.78x | 1.22x | 2.50x | 1.17x | 1.06x | 28/30 |
| san_parse_all | 1.09x | 1.93x | N/A | 4.20x | N/A | N/A | 12/12 |
| san_render_native | 1.07x | 12.57x | N/A | 2.67x | N/A | N/A | 12/12 |
| apply_children_full | 1.20x | 1.21x | 1.31x | 6.10x | 1.25x | 1.38x | 29/30 |
| make_unmake_full | 1.27x | N/A | N/A | 1.35x | N/A | N/A | 6/6 |
| startpos | 1.08x | 1.18x | 66.16x | 133.12x | 156.65x | 135.07x | 5/5 |
| chess960_materialize | 1.18x | 1.90x | 1.54x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.29x | 3.54x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.30x | 39.58x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.84x | 1.51x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.27x | 20.19x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.40x | 6.45x | 2.11x | 1.32x | 2.48x | 2.92x | 10/10 |
| corpus_materialize | 1.07x | 1.61x | 1.38x | 1.10x | 1.86x | 1.19x | 10/10 |
| corpus_uci_sorted | 1.07x | 2.00x | 2.84x | 1.92x | 2.50x | 1.37x | 10/10 |
| replay_trusted_native | 1.13x | 0.63x | 1.64x | 1.66x | 1.79x | 1.79x | 8/10 |
| replay_checked_native | 1.05x | 2.62x | 1.13x | 8.65x | 7.51x | 9.03x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
