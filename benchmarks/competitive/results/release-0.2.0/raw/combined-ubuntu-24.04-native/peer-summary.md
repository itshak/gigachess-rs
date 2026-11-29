| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.34x | 4.49x | 1.94x | 1.64x | 2.59x | 2.00x | 30/30 |
| materialize | 1.33x | 2.36x | 1.77x | 1.85x | 2.76x | 2.08x | 30/30 |
| perft_bulk_d4 | 1.40x | 3.96x | 1.63x | 1.23x | 2.46x | 1.95x | 29/30 |
| perft_full_d3 | 2.60x | 1.57x | 1.78x | 1.76x | 2.34x | 1.96x | 30/30 |
| fen_parse | 1.06x | 1.27x | 1.55x | 1.12x | 1.41x | 1.12x | 30/30 |
| fen_write_native_ep | 1.57x | 4.92x | 10.33x | 2.13x | 27.58x | 2.19x | 30/30 |
| snapshot | 1.67x | 1.67x | 1.33x | 4.00x | 1.33x | 1.33x | 30/30 |
| san_parse_all | 1.89x | 1.81x | N/A | 4.09x | N/A | N/A | 12/12 |
| san_render_native | 1.94x | 8.89x | N/A | 2.08x | N/A | N/A | 12/12 |
| apply_children_full | 2.20x | 2.11x | 1.33x | 3.98x | 1.30x | 1.68x | 30/30 |
| make_unmake_full | 1.48x | N/A | N/A | 1.10x | N/A | N/A | 5/6 |
| startpos | 147.84x | 1.00x | 78.77x | 149.62x | 173.38x | 143.79x | 4/5 |
| chess960_materialize | 1.34x | 1.80x | 1.69x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.57x | 2.50x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.02x | 39.92x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.64x | 1.64x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.44x | 20.54x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.17x | 6.47x | 2.39x | 1.34x | 2.98x | 2.69x | 10/10 |
| corpus_materialize | 1.04x | 1.48x | 1.34x | 1.13x | 1.81x | 1.24x | 10/10 |
| corpus_uci_sorted | 2.42x | 2.30x | 2.97x | 2.20x | 2.87x | 1.55x | 10/10 |
| replay_trusted_native | 1.84x | 0.79x | 1.45x | 1.44x | 1.98x | 2.33x | 8/10 |
| replay_checked_native | 1.56x | 2.00x | 1.12x | 8.53x | 8.24x | 9.83x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
