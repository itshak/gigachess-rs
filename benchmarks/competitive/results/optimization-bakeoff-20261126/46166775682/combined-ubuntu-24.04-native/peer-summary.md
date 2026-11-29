| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.08x | 4.50x | 1.90x | 1.64x | 2.29x | 1.97x | 30/30 |
| materialize | 1.00x | 2.01x | 1.64x | 1.64x | 2.33x | 1.61x | 30/30 |
| perft_bulk_d4 | 1.07x | 4.05x | 1.63x | 1.24x | 2.26x | 1.95x | 29/30 |
| perft_full_d3 | 1.25x | 1.71x | 2.05x | 1.84x | 2.41x | 2.70x | 30/30 |
| fen_parse | 1.03x | 1.45x | 1.53x | 1.32x | 1.58x | 1.42x | 30/30 |
| fen_write_native_ep | 0.94x | 4.67x | 9.54x | 1.92x | 26.78x | 2.42x | 30/30 |
| snapshot | 1.00x | 1.84x | 1.15x | 4.32x | 1.15x | 1.38x | 30/30 |
| san_parse_all | 1.03x | 1.81x | N/A | 4.18x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.37x | N/A | 2.13x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.08x | 1.32x | 4.09x | 1.32x | 1.67x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.18x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.12x | 91.13x | 163.15x | 199.14x | 181.48x | 5/5 |
| chess960_materialize | 1.01x | 1.60x | 1.55x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.61x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 42.32x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.61x | 1.63x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.32x | 33.77x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.39x | 6.43x | 2.54x | 1.28x | 2.90x | 2.77x | 10/10 |
| corpus_materialize | 1.00x | 1.37x | 1.30x | 1.04x | 1.67x | 1.15x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.24x | 2.94x | 2.22x | 2.86x | 1.54x | 10/10 |
| replay_trusted_native | 1.04x | 0.88x | 1.62x | 1.60x | 2.19x | 2.58x | 9/10 |
| replay_checked_native | 1.01x | 2.34x | 1.16x | 9.28x | 8.99x | 10.61x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
