| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.08x | 1.74x | 1.51x | 2.03x | 1.44x | 30/30 |
| materialize | 1.07x | 2.44x | 1.96x | 1.93x | 2.94x | 2.01x | 30/30 |
| perft_bulk_d4 | 1.07x | 3.19x | 1.70x | 1.26x | 2.12x | 1.89x | 29/30 |
| perft_full_d3 | 1.15x | 1.58x | 1.91x | 1.64x | 2.20x | 1.88x | 30/30 |
| fen_parse | 0.93x | 1.58x | 1.36x | 1.09x | 1.39x | 1.10x | 30/30 |
| fen_write_native_ep | 0.99x | 3.14x | 10.18x | 1.97x | 29.06x | 2.29x | 30/30 |
| snapshot | 1.00x | 1.74x | 1.25x | 3.24x | 1.25x | 1.00x | 27/30 |
| san_parse_all | 0.99x | 1.92x | N/A | 4.50x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 9.26x | N/A | 2.20x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.18x | 1.48x | 4.30x | 1.38x | 1.56x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.20x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.36x | 56.81x | 106.73x | 121.05x | 102.53x | 5/5 |
| chess960_materialize | 1.00x | 1.82x | 1.76x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.16x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 40.78x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.61x | 1.54x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.88x | 20.13x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 4.87x | 2.44x | 1.34x | 2.48x | 3.35x | 10/10 |
| corpus_materialize | 0.99x | 1.50x | 1.40x | 1.13x | 1.82x | 1.24x | 10/10 |
| corpus_uci_sorted | 1.02x | 1.98x | 3.05x | 2.24x | 2.98x | 1.57x | 10/10 |
| replay_trusted_native | 1.02x | 0.93x | 1.75x | 1.68x | 2.35x | 2.14x | 9/10 |
| replay_checked_native | 1.01x | 2.09x | 1.15x | 8.97x | 8.69x | 9.93x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
