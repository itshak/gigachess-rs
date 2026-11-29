| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.30x | 1.72x | 1.55x | 2.18x | 1.59x | 30/30 |
| materialize | 1.04x | 2.29x | 1.84x | 1.37x | 2.40x | 1.74x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.21x | 1.72x | 1.35x | 2.15x | 1.85x | 30/30 |
| perft_full_d3 | 1.24x | 1.75x | 2.08x | 1.60x | 2.45x | 2.28x | 30/30 |
| fen_parse | 0.98x | 1.48x | 1.48x | 1.22x | 2.30x | 1.33x | 30/30 |
| fen_write_native_ep | 1.01x | 2.69x | 9.37x | 1.70x | 26.06x | 2.03x | 30/30 |
| snapshot | 1.00x | 1.77x | 1.64x | 2.89x | 1.14x | 1.13x | 30/30 |
| san_parse_all | 1.01x | 2.17x | N/A | 3.89x | N/A | N/A | 12/12 |
| san_render_native | 0.97x | 10.69x | N/A | 2.16x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 2.21x | 1.43x | 5.30x | 1.38x | 1.40x | 30/30 |
| make_unmake_full | 0.97x | N/A | N/A | 1.33x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.33x | 73.36x | 106.37x | 177.48x | 108.45x | 5/5 |
| chess960_materialize | 0.94x | 1.81x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.99x | 2.41x | 1.56x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 21.56x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.22x | 1.19x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 20.15x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 3.43x | 1.91x | 1.34x | 2.18x | 1.99x | 10/10 |
| corpus_materialize | 1.00x | 2.05x | 1.84x | 1.36x | 3.00x | 1.75x | 10/10 |
| corpus_uci_sorted | 0.98x | 2.03x | 2.93x | 2.21x | 2.76x | 1.58x | 10/10 |
| replay_trusted_native | 0.97x | 1.03x | 2.12x | 2.24x | 3.38x | 3.04x | 10/10 |
| replay_checked_native | 0.99x | 2.67x | 1.15x | 6.24x | 7.18x | 7.91x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
