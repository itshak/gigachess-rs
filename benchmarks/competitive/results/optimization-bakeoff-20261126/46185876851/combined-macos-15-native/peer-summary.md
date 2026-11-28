| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.86x | 4.87x | 1.69x | 1.62x | 2.20x | 1.96x | 30/30 |
| materialize | 0.91x | 2.01x | 1.60x | 1.15x | 2.43x | 1.39x | 29/30 |
| perft_bulk_d4 | 0.98x | 4.12x | 1.61x | 1.39x | 2.09x | 2.18x | 30/30 |
| perft_full_d3 | 0.98x | 1.74x | 1.86x | 1.56x | 2.13x | 2.18x | 30/30 |
| fen_parse | 0.91x | 1.33x | 1.36x | 1.35x | 1.69x | 1.44x | 30/30 |
| fen_write_native_ep | 0.98x | 4.17x | 9.06x | 1.74x | 28.09x | 2.15x | 30/30 |
| snapshot | 0.89x | 1.59x | 1.17x | 2.30x | 1.16x | 0.94x | 22/30 |
| san_parse_all | 0.94x | 1.81x | N/A | 4.05x | N/A | N/A | 12/12 |
| san_render_native | 0.97x | 12.26x | N/A | 2.94x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 1.17x | 1.25x | 5.48x | 1.14x | 1.27x | 29/30 |
| make_unmake_full | 0.94x | N/A | N/A | 1.25x | N/A | N/A | 6/6 |
| startpos | 0.88x | 1.15x | 73.30x | 142.40x | 172.97x | 150.03x | 5/5 |
| chess960_materialize | 1.12x | 1.68x | 1.48x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.08x | 3.28x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.21x | 37.92x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.86x | 1.65x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.12x | 20.59x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.10x | 6.27x | 1.89x | 1.37x | 2.27x | 2.99x | 10/10 |
| corpus_materialize | 0.84x | 2.09x | 1.45x | 1.20x | 2.07x | 1.28x | 10/10 |
| corpus_uci_sorted | 0.86x | 1.73x | 2.58x | 1.67x | 2.48x | 1.27x | 10/10 |
| replay_trusted_native | 0.94x | 0.67x | 1.86x | 2.01x | 1.97x | 2.17x | 8/10 |
| replay_checked_native | 0.91x | 2.64x | 1.27x | 10.30x | 8.49x | 11.92x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
