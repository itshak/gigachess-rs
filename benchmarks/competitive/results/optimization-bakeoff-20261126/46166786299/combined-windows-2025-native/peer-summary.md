| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.95x | 4.68x | 1.69x | 1.62x | 2.49x | 2.04x | 30/30 |
| materialize | 0.98x | 2.09x | 1.38x | 1.14x | 2.28x | 1.48x | 29/30 |
| perft_bulk_d4 | 1.04x | 4.52x | 1.68x | 1.51x | 2.67x | 2.35x | 30/30 |
| perft_full_d3 | 1.17x | 2.45x | 1.76x | 1.48x | 2.39x | 2.16x | 30/30 |
| fen_parse | 0.86x | 1.15x | 1.26x | 1.26x | 2.26x | 1.26x | 30/30 |
| fen_write_native_ep | 0.93x | 3.75x | 7.13x | 1.50x | 29.37x | 1.97x | 30/30 |
| snapshot | 0.66x | 1.53x | 1.18x | 2.39x | 1.18x | 1.00x | 25/30 |
| san_parse_all | 0.92x | 1.83x | N/A | 4.54x | N/A | N/A | 12/12 |
| san_render_native | 1.03x | 9.57x | N/A | 3.54x | N/A | N/A | 12/12 |
| apply_children_full | 1.03x | 2.00x | 1.38x | 8.44x | 1.56x | 1.73x | 30/30 |
| make_unmake_full | 1.02x | N/A | N/A | 1.32x | N/A | N/A | 6/6 |
| startpos | 0.75x | 0.87x | 59.96x | 106.82x | 161.89x | 109.73x | 4/5 |
| chess960_materialize | 0.96x | 1.59x | 1.35x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.96x | 2.83x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.04x | 20.97x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.17x | 1.11x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.96x | 18.20x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.02x | 4.45x | 1.82x | 1.35x | 2.38x | 2.18x | 10/10 |
| corpus_materialize | 1.05x | 1.84x | 1.41x | 1.21x | 2.82x | 1.52x | 10/10 |
| corpus_uci_sorted | 1.02x | 1.88x | 2.38x | 1.97x | 2.27x | 1.51x | 10/10 |
| replay_trusted_native | 1.09x | 1.12x | 1.91x | 2.44x | 3.97x | 5.00x | 9/10 |
| replay_checked_native | 0.91x | 2.25x | 1.00x | 5.62x | 6.53x | 7.57x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
