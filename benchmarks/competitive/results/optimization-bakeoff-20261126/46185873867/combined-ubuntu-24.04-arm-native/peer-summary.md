| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.43x | 1.69x | 1.82x | 2.20x | 2.19x | 30/30 |
| materialize | 1.02x | 1.97x | 1.56x | 1.36x | 2.18x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.03x | 1.63x | 1.48x | 2.11x | 2.15x | 30/30 |
| perft_full_d3 | 1.14x | 1.67x | 1.81x | 1.51x | 2.22x | 2.11x | 30/30 |
| fen_parse | 1.02x | 1.24x | 1.34x | 1.28x | 1.78x | 1.41x | 30/30 |
| fen_write_native_ep | 1.00x | 4.51x | 9.34x | 1.56x | 29.94x | 2.39x | 30/30 |
| snapshot | 0.99x | 1.10x | 1.04x | 1.47x | 1.04x | 0.95x | 24/30 |
| san_parse_all | 1.00x | 1.84x | N/A | 4.26x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 12.36x | N/A | 2.67x | N/A | N/A | 12/12 |
| apply_children_full | 1.01x | 1.26x | 1.49x | 4.06x | 1.21x | 1.21x | 30/30 |
| make_unmake_full | 1.01x | N/A | N/A | 1.57x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.31x | 76.42x | 127.35x | 169.78x | 135.44x | 5/5 |
| chess960_materialize | 1.01x | 1.72x | 1.58x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.03x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 25.47x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.36x | 1.48x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 19.13x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.87x | 1.88x | 1.50x | 2.20x | 2.41x | 10/10 |
| corpus_materialize | 1.00x | 1.62x | 1.55x | 1.23x | 1.92x | 1.40x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.11x | 3.12x | 2.08x | 2.86x | 1.46x | 10/10 |
| replay_trusted_native | 1.00x | 0.62x | 1.66x | 2.00x | 2.26x | 2.29x | 8/10 |
| replay_checked_native | 1.02x | 2.37x | 1.16x | 7.68x | 6.94x | 8.95x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
