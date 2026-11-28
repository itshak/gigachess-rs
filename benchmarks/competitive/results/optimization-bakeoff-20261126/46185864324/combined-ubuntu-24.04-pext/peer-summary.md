| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 5.08x | 1.75x | 1.78x | 2.79x | 2.04x | 30/30 |
| materialize | 1.01x | 2.21x | 1.79x | 1.20x | 2.28x | 1.50x | 30/30 |
| perft_bulk_d4 | 1.02x | 4.40x | 1.71x | 1.43x | 2.74x | 2.23x | 30/30 |
| perft_full_d3 | 1.34x | 2.07x | 2.11x | 1.60x | 3.04x | 3.05x | 30/30 |
| fen_parse | 0.82x | 1.17x | 1.31x | 0.99x | 1.84x | 1.20x | 25/30 |
| fen_write_native_ep | 1.00x | 4.03x | 9.65x | 1.82x | 27.61x | 2.09x | 30/30 |
| snapshot | 1.90x | 1.92x | 1.25x | 3.74x | 1.25x | 1.25x | 30/30 |
| san_parse_all | 1.00x | 2.25x | N/A | 3.87x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 10.36x | N/A | 2.13x | N/A | N/A | 12/12 |
| apply_children_full | 0.92x | 1.87x | 1.25x | 4.38x | 1.41x | 1.60x | 30/30 |
| make_unmake_full | 1.02x | N/A | N/A | 1.21x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.20x | 100.60x | 135.16x | 233.65x | 163.57x | 5/5 |
| chess960_materialize | 1.02x | 2.02x | 1.61x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.94x | 3.12x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 20.61x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.24x | 1.26x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 18.83x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.05x | 4.86x | 1.89x | 1.43x | 2.63x | 2.14x | 10/10 |
| corpus_materialize | 0.99x | 1.90x | 1.75x | 1.23x | 2.86x | 1.53x | 10/10 |
| corpus_uci_sorted | 0.98x | 2.29x | 3.10x | 2.31x | 2.94x | 1.63x | 10/10 |
| replay_trusted_native | 0.94x | 1.13x | 1.92x | 2.20x | 3.84x | 4.69x | 10/10 |
| replay_checked_native | 0.97x | 2.91x | 1.05x | 6.18x | 7.10x | 8.20x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
