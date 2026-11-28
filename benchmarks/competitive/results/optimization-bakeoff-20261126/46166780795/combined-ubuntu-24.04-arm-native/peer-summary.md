| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.45x | 1.69x | 1.82x | 2.20x | 2.19x | 30/30 |
| materialize | 1.02x | 1.98x | 1.55x | 1.36x | 2.18x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.03x | 4.03x | 1.62x | 1.48x | 2.08x | 2.14x | 30/30 |
| perft_full_d3 | 1.13x | 1.67x | 1.81x | 1.51x | 2.22x | 2.10x | 30/30 |
| fen_parse | 1.01x | 1.24x | 1.34x | 1.28x | 1.77x | 1.41x | 30/30 |
| fen_write_native_ep | 0.99x | 4.47x | 9.25x | 1.57x | 29.73x | 2.39x | 30/30 |
| snapshot | 0.99x | 1.08x | 1.04x | 1.47x | 1.04x | 0.95x | 22/30 |
| san_parse_all | 1.00x | 1.85x | N/A | 4.24x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 12.43x | N/A | 2.68x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 1.24x | 1.47x | 3.99x | 1.20x | 1.19x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.55x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.30x | 76.33x | 129.43x | 172.19x | 138.15x | 5/5 |
| chess960_materialize | 1.00x | 1.72x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.05x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 25.24x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.37x | 1.48x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.99x | 18.90x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.10x | 4.90x | 1.86x | 1.48x | 2.18x | 2.42x | 10/10 |
| corpus_materialize | 1.00x | 1.62x | 1.53x | 1.23x | 1.90x | 1.39x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.12x | 2.91x | 2.08x | 2.86x | 1.46x | 10/10 |
| replay_trusted_native | 1.00x | 0.63x | 1.67x | 2.02x | 2.26x | 2.30x | 8/10 |
| replay_checked_native | 1.01x | 2.36x | 1.15x | 7.72x | 6.90x | 8.91x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
