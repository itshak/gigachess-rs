| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.44x | 1.69x | 1.86x | 2.20x | 2.19x | 30/30 |
| materialize | 1.01x | 1.97x | 1.55x | 1.35x | 2.17x | 1.50x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.05x | 1.64x | 1.49x | 2.10x | 2.15x | 30/30 |
| perft_full_d3 | 1.13x | 1.67x | 1.81x | 1.50x | 2.21x | 2.09x | 30/30 |
| fen_parse | 1.02x | 1.25x | 1.33x | 1.28x | 1.77x | 1.39x | 30/30 |
| fen_write_native_ep | 1.00x | 4.49x | 9.32x | 1.56x | 29.72x | 2.40x | 30/30 |
| snapshot | 1.00x | 1.10x | 1.06x | 1.47x | 1.05x | 0.95x | 24/30 |
| san_parse_all | 1.00x | 1.85x | N/A | 4.31x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 12.33x | N/A | 2.66x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 1.26x | 1.49x | 4.04x | 1.21x | 1.21x | 30/30 |
| make_unmake_full | 1.01x | N/A | N/A | 1.57x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.31x | 76.45x | 129.27x | 171.92x | 135.94x | 5/5 |
| chess960_materialize | 1.02x | 1.72x | 1.58x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.04x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.97x | 25.35x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.41x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.98x | 19.18x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.86x | 1.85x | 1.49x | 2.17x | 2.41x | 10/10 |
| corpus_materialize | 1.00x | 1.62x | 1.53x | 1.22x | 1.92x | 1.38x | 10/10 |
| corpus_uci_sorted | 0.99x | 2.10x | 2.91x | 2.08x | 2.84x | 1.45x | 10/10 |
| replay_trusted_native | 1.02x | 0.64x | 1.71x | 2.05x | 2.29x | 2.35x | 8/10 |
| replay_checked_native | 1.03x | 2.39x | 1.16x | 7.73x | 6.96x | 8.96x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
