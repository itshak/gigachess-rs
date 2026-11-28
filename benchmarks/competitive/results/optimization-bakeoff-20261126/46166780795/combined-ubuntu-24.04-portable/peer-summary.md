| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 3.33x | 1.68x | 1.53x | 2.16x | 1.56x | 30/30 |
| materialize | 1.00x | 2.13x | 1.88x | 1.35x | 2.50x | 1.63x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.31x | 1.78x | 1.38x | 2.23x | 1.92x | 30/30 |
| perft_full_d3 | 1.17x | 1.60x | 1.86x | 1.49x | 2.21x | 2.10x | 30/30 |
| fen_parse | 1.00x | 1.45x | 1.56x | 1.23x | 2.30x | 1.40x | 30/30 |
| fen_write_native_ep | 0.96x | 2.82x | 8.88x | 1.60x | 25.99x | 1.93x | 30/30 |
| snapshot | 1.00x | 1.68x | 1.23x | 3.04x | 1.02x | 1.08x | 30/30 |
| san_parse_all | 1.00x | 2.19x | N/A | 4.28x | N/A | N/A | 12/12 |
| san_render_native | 1.15x | 10.64x | N/A | 2.29x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.24x | 1.53x | 4.48x | 1.40x | 1.35x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.40x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.33x | 64.30x | 109.44x | 182.74x | 120.53x | 5/5 |
| chess960_materialize | 0.99x | 1.64x | 1.59x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.03x | 2.38x | 1.60x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 27.65x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.22x | 1.22x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.94x | 19.27x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.11x | 4.27x | 2.13x | 1.41x | 2.34x | 2.84x | 10/10 |
| corpus_materialize | 1.01x | 1.62x | 1.65x | 1.18x | 2.10x | 1.40x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.21x | 3.20x | 2.44x | 3.07x | 1.73x | 10/10 |
| replay_trusted_native | 0.97x | 0.86x | 1.66x | 1.90x | 2.58x | 2.39x | 9/10 |
| replay_checked_native | 0.97x | 2.26x | 1.10x | 7.81x | 7.96x | 8.95x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
