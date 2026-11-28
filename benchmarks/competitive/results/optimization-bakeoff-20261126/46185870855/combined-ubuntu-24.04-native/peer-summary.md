| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.07x | 4.50x | 1.89x | 1.62x | 2.27x | 2.03x | 30/30 |
| materialize | 1.03x | 2.06x | 1.60x | 1.66x | 2.37x | 1.63x | 30/30 |
| perft_bulk_d4 | 1.08x | 4.05x | 1.65x | 1.26x | 2.33x | 2.00x | 29/30 |
| perft_full_d3 | 1.18x | 1.63x | 1.91x | 1.73x | 2.33x | 1.99x | 30/30 |
| fen_parse | 0.92x | 1.21x | 1.46x | 1.08x | 1.41x | 1.24x | 30/30 |
| fen_write_native_ep | 1.00x | 5.41x | 10.53x | 1.93x | 28.41x | 2.65x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.01x | 4.67x | 1.00x | 1.33x | 30/30 |
| san_parse_all | 0.96x | 1.71x | N/A | 3.90x | N/A | N/A | 12/12 |
| san_render_native | 0.97x | 9.29x | N/A | 2.09x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.15x | 1.40x | 4.12x | 1.44x | 1.66x | 30/30 |
| make_unmake_full | 0.94x | N/A | N/A | 1.13x | N/A | N/A | 6/6 |
| startpos | 0.80x | 1.00x | 81.43x | 138.06x | 175.89x | 154.91x | 4/5 |
| chess960_materialize | 1.02x | 1.59x | 1.47x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.56x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.06x | 40.08x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.60x | 1.60x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.34x | 31.79x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.25x | 5.79x | 2.28x | 1.15x | 2.60x | 2.52x | 10/10 |
| corpus_materialize | 0.98x | 1.35x | 1.25x | 1.02x | 1.66x | 1.12x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.37x | 3.01x | 2.29x | 2.86x | 1.56x | 10/10 |
| replay_trusted_native | 1.02x | 0.86x | 1.60x | 1.53x | 2.14x | 2.46x | 9/10 |
| replay_checked_native | 0.99x | 2.35x | 1.24x | 9.10x | 9.05x | 10.39x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
