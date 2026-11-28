| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.08x | 5.20x | 1.80x | 1.75x | 2.54x | 2.28x | 30/30 |
| materialize | 1.05x | 2.07x | 1.39x | 1.42x | 2.39x | 1.60x | 30/30 |
| perft_bulk_d4 | 1.07x | 4.28x | 1.69x | 1.41x | 2.41x | 2.16x | 30/30 |
| perft_full_d3 | 1.26x | 1.69x | 1.79x | 1.59x | 2.35x | 2.26x | 30/30 |
| fen_parse | 1.01x | 1.38x | 1.53x | 1.35x | 2.39x | 1.54x | 30/30 |
| fen_write_native_ep | 1.00x | 4.21x | 8.07x | 1.53x | 30.91x | 1.94x | 30/30 |
| snapshot | 1.01x | 1.97x | 1.01x | 4.09x | 1.00x | 1.01x | 23/30 |
| san_parse_all | 1.02x | 2.07x | N/A | 5.64x | N/A | N/A | 12/12 |
| san_render_native | 1.05x | 11.22x | N/A | 3.89x | N/A | N/A | 12/12 |
| apply_children_full | 1.01x | 2.25x | 1.36x | 9.26x | 1.44x | 1.61x | 30/30 |
| make_unmake_full | 1.02x | N/A | N/A | 1.35x | N/A | N/A | 6/6 |
| startpos | 0.99x | 1.28x | 85.10x | 160.76x | 256.60x | 188.88x | 5/5 |
| chess960_materialize | 1.08x | 1.65x | 1.35x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.10x | 2.95x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.12x | 29.37x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.31x | 1.30x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.01x | 20.85x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.01x | 5.41x | 1.92x | 1.46x | 2.45x | 2.44x | 10/10 |
| corpus_materialize | 1.03x | 1.61x | 1.39x | 1.24x | 2.06x | 1.40x | 10/10 |
| corpus_uci_sorted | 0.98x | 1.74x | 2.16x | 1.84x | 2.18x | 1.39x | 10/10 |
| replay_trusted_native | 1.04x | 0.86x | 1.67x | 2.15x | 2.72x | 3.12x | 9/10 |
| replay_checked_native | 0.97x | 2.37x | 1.06x | 8.48x | 7.86x | 9.53x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
