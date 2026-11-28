| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.00x | 4.83x | 1.77x | 1.72x | 2.66x | 2.15x | 30/30 |
| materialize | 1.00x | 2.03x | 1.34x | 1.15x | 2.32x | 1.56x | 30/30 |
| perft_bulk_d4 | 1.02x | 4.27x | 1.69x | 1.49x | 2.57x | 2.37x | 30/30 |
| perft_full_d3 | 1.28x | 1.91x | 1.98x | 1.64x | 2.67x | 2.38x | 30/30 |
| fen_parse | 1.01x | 1.39x | 1.53x | 1.39x | 2.25x | 1.46x | 30/30 |
| fen_write_native_ep | 1.00x | 3.94x | 7.74x | 1.58x | 31.18x | 1.98x | 30/30 |
| snapshot | 0.99x | 1.85x | 1.26x | 4.15x | 1.25x | 1.10x | 29/30 |
| san_parse_all | 1.00x | 1.97x | N/A | 4.78x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.25x | N/A | 3.29x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 1.89x | 1.27x | 8.07x | 1.48x | 1.65x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.28x | N/A | N/A | 6/6 |
| startpos | 1.01x | 1.01x | 88.66x | 134.46x | 208.47x | 144.09x | 5/5 |
| chess960_materialize | 0.99x | 1.62x | 1.33x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.98x | 2.94x | 1.58x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 20.07x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.24x | 1.21x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.99x | 19.72x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.00x | 5.29x | 1.91x | 1.43x | 2.62x | 2.22x | 10/10 |
| corpus_materialize | 0.88x | 1.88x | 1.41x | 1.24x | 2.66x | 1.39x | 10/10 |
| corpus_uci_sorted | 0.99x | 1.89x | 2.39x | 1.97x | 2.28x | 1.50x | 10/10 |
| replay_trusted_native | 1.18x | 1.24x | 2.18x | 2.68x | 4.70x | 6.13x | 10/10 |
| replay_checked_native | 0.94x | 2.32x | 1.02x | 5.87x | 7.19x | 8.35x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
