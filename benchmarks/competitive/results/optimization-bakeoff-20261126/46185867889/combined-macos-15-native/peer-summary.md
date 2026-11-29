| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 5.23x | 1.82x | 1.93x | 2.49x | 2.06x | 30/30 |
| materialize | 1.00x | 1.97x | 1.41x | 1.05x | 2.22x | 1.36x | 28/30 |
| perft_bulk_d4 | 1.09x | 4.46x | 1.65x | 1.34x | 2.05x | 1.97x | 30/30 |
| perft_full_d3 | 1.15x | 1.74x | 1.94x | 1.54x | 2.30x | 2.25x | 30/30 |
| fen_parse | 0.91x | 1.23x | 1.30x | 1.38x | 1.65x | 1.52x | 30/30 |
| fen_write_native_ep | 0.95x | 4.33x | 8.62x | 1.67x | 26.06x | 2.11x | 30/30 |
| snapshot | 0.99x | 1.67x | 1.11x | 2.39x | 1.14x | 0.99x | 27/30 |
| san_parse_all | 1.02x | 1.81x | N/A | 3.74x | N/A | N/A | 12/12 |
| san_render_native | 1.06x | 12.22x | N/A | 2.80x | N/A | N/A | 12/12 |
| apply_children_full | 1.08x | 1.13x | 1.22x | 5.76x | 1.15x | 1.33x | 28/30 |
| make_unmake_full | 1.06x | N/A | N/A | 1.31x | N/A | N/A | 6/6 |
| startpos | 1.27x | 1.18x | 73.68x | 144.00x | 173.58x | 133.69x | 5/5 |
| chess960_materialize | 1.48x | 1.78x | 1.63x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.13x | 3.30x | 1.63x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.04x | 38.30x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.50x | 1.38x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.13x | 20.36x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 6.15x | 1.97x | 1.42x | 2.26x | 2.60x | 10/10 |
| corpus_materialize | 1.08x | 1.45x | 1.43x | 1.08x | 1.98x | 1.24x | 10/10 |
| corpus_uci_sorted | 1.15x | 1.89x | 2.57x | 1.93x | 2.54x | 1.39x | 10/10 |
| replay_trusted_native | 1.40x | 0.71x | 1.64x | 1.67x | 1.81x | 1.78x | 8/10 |
| replay_checked_native | 0.99x | 2.72x | 1.26x | 10.76x | 8.68x | 11.71x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
