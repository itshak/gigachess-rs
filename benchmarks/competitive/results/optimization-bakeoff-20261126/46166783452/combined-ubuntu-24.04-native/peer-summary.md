| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.08x | 4.48x | 1.90x | 1.63x | 2.29x | 1.98x | 30/30 |
| materialize | 1.00x | 2.01x | 1.62x | 1.63x | 2.30x | 1.59x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.99x | 1.62x | 1.23x | 2.34x | 1.94x | 29/30 |
| perft_full_d3 | 1.26x | 1.72x | 1.99x | 1.87x | 2.50x | 2.13x | 30/30 |
| fen_parse | 1.02x | 1.45x | 1.62x | 1.31x | 1.56x | 1.43x | 30/30 |
| fen_write_native_ep | 0.99x | 4.90x | 10.16x | 2.10x | 29.28x | 2.56x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.00x | 4.67x | 1.00x | 1.33x | 30/30 |
| san_parse_all | 1.02x | 1.79x | N/A | 4.19x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 9.36x | N/A | 2.10x | N/A | N/A | 12/12 |
| apply_children_full | 0.98x | 2.10x | 1.33x | 4.02x | 1.41x | 1.62x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.15x | N/A | N/A | 6/6 |
| startpos | 0.89x | 1.00x | 81.48x | 148.47x | 174.99x | 160.36x | 4/5 |
| chess960_materialize | 1.05x | 1.65x | 1.57x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.58x | 1.61x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 40.73x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.56x | 1.57x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.99x | 24.53x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.40x | 6.47x | 2.55x | 1.38x | 2.92x | 2.79x | 10/10 |
| corpus_materialize | 1.01x | 1.38x | 1.31x | 1.06x | 1.67x | 1.15x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.25x | 2.88x | 2.22x | 2.77x | 1.55x | 10/10 |
| replay_trusted_native | 1.04x | 0.87x | 1.61x | 1.58x | 2.19x | 2.52x | 9/10 |
| replay_checked_native | 0.97x | 2.24x | 1.20x | 9.08x | 8.67x | 10.20x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
