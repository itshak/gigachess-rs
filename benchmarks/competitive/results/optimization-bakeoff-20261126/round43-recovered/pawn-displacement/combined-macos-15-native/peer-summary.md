| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.97x | 5.27x | 1.66x | 1.95x | 2.37x | 2.28x | 30/30 |
| materialize | 1.07x | 2.01x | 1.55x | 1.17x | 2.51x | 1.50x | 28/30 |
| perft_bulk_d4 | 1.08x | 4.49x | 1.62x | 1.31x | 2.10x | 2.04x | 30/30 |
| perft_full_d3 | 1.10x | 1.67x | 2.01x | 1.43x | 2.14x | 2.15x | 30/30 |
| fen_parse | 0.95x | 1.21x | 1.33x | 1.33x | 1.58x | 1.33x | 29/30 |
| fen_write_native_ep | 1.00x | 4.16x | 9.03x | 1.81x | 29.62x | 2.20x | 30/30 |
| snapshot | 0.96x | 1.73x | 1.14x | 2.78x | 1.19x | 1.21x | 30/30 |
| san_parse_all | 1.00x | 1.96x | N/A | 3.76x | N/A | N/A | 12/12 |
| san_render_native | 0.94x | 11.77x | N/A | 2.57x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 1.22x | 1.30x | 6.45x | 1.24x | 1.51x | 29/30 |
| make_unmake_full | 0.89x | N/A | N/A | 1.27x | N/A | N/A | 6/6 |
| startpos | 1.33x | 1.22x | 68.66x | 191.18x | 178.29x | 156.53x | 5/5 |
| chess960_materialize | 1.07x | 1.81x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.98x | 3.32x | 1.55x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.09x | 38.70x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.70x | 1.53x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.05x | 20.58x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.12x | 6.56x | 2.24x | 1.23x | 2.43x | 2.59x | 10/10 |
| corpus_materialize | 1.03x | 1.50x | 1.37x | 1.34x | 2.13x | 1.35x | 10/10 |
| corpus_uci_sorted | 1.06x | 1.86x | 2.54x | 1.86x | 2.35x | 1.34x | 10/10 |
| replay_trusted_native | 1.04x | 0.65x | 1.62x | 1.76x | 1.83x | 1.76x | 8/10 |
| replay_checked_native | 1.02x | 2.58x | 1.24x | 8.96x | 8.30x | 10.30x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
