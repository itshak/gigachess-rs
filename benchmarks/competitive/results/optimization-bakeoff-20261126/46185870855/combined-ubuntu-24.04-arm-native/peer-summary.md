| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.43x | 1.69x | 1.82x | 2.20x | 2.19x | 30/30 |
| materialize | 1.02x | 1.97x | 1.57x | 1.35x | 2.19x | 1.50x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.03x | 1.64x | 1.48x | 2.10x | 2.15x | 30/30 |
| perft_full_d3 | 1.12x | 1.66x | 1.80x | 1.50x | 2.22x | 2.09x | 30/30 |
| fen_parse | 1.02x | 1.25x | 1.33x | 1.27x | 1.76x | 1.38x | 30/30 |
| fen_write_native_ep | 1.00x | 4.47x | 9.23x | 1.57x | 29.92x | 2.38x | 30/30 |
| snapshot | 1.01x | 1.12x | 1.05x | 1.47x | 1.06x | 0.95x | 24/30 |
| san_parse_all | 1.00x | 1.85x | N/A | 4.20x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 12.26x | N/A | 2.65x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 1.24x | 1.47x | 4.01x | 1.20x | 1.22x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.56x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.30x | 77.35x | 128.00x | 171.24x | 133.65x | 5/5 |
| chess960_materialize | 1.01x | 1.73x | 1.59x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.01x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.98x | 24.65x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.36x | 1.47x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.98x | 18.77x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.80x | 1.86x | 1.47x | 2.19x | 2.40x | 10/10 |
| corpus_materialize | 1.00x | 1.60x | 1.53x | 1.22x | 1.92x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.12x | 2.94x | 2.10x | 2.87x | 1.47x | 10/10 |
| replay_trusted_native | 1.02x | 0.64x | 1.67x | 2.04x | 2.28x | 2.33x | 8/10 |
| replay_checked_native | 1.00x | 2.31x | 1.14x | 7.54x | 6.83x | 8.77x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
