| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.90x | 4.77x | 1.56x | 1.76x | 2.25x | 2.04x | 30/30 |
| materialize | 0.96x | 1.77x | 1.39x | 1.07x | 2.16x | 1.21x | 27/30 |
| perft_bulk_d4 | 0.98x | 4.20x | 1.58x | 1.39x | 2.00x | 1.89x | 29/30 |
| perft_full_d3 | 0.94x | 1.52x | 1.65x | 1.32x | 1.86x | 1.97x | 30/30 |
| fen_parse | 0.86x | 1.18x | 1.22x | 1.20x | 1.46x | 1.31x | 28/30 |
| fen_write_native_ep | 1.08x | 4.13x | 8.59x | 1.70x | 27.40x | 2.24x | 30/30 |
| snapshot | 1.12x | 1.75x | 1.15x | 2.47x | 1.18x | 1.18x | 28/30 |
| san_parse_all | 1.01x | 1.86x | N/A | 4.13x | N/A | N/A | 12/12 |
| san_render_native | 0.95x | 13.09x | N/A | 2.89x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 1.13x | 1.18x | 5.85x | 1.17x | 1.30x | 27/30 |
| make_unmake_full | 0.90x | N/A | N/A | 1.13x | N/A | N/A | 5/6 |
| startpos | 1.09x | 1.25x | 67.08x | 135.26x | 162.95x | 146.04x | 5/5 |
| chess960_materialize | 0.88x | 1.77x | 1.67x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.75x | 2.80x | 1.19x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 41.86x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.43x | 1.46x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.25x | 21.17x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 6.43x | 2.06x | 1.34x | 2.46x | 2.85x | 10/10 |
| corpus_materialize | 1.22x | 1.75x | 1.52x | 1.21x | 2.17x | 1.34x | 10/10 |
| corpus_uci_sorted | 1.03x | 1.74x | 2.45x | 1.69x | 2.34x | 1.32x | 10/10 |
| replay_trusted_native | 0.94x | 0.60x | 1.48x | 1.62x | 1.69x | 1.71x | 8/10 |
| replay_checked_native | 1.03x | 2.57x | 1.25x | 9.02x | 7.90x | 9.64x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
