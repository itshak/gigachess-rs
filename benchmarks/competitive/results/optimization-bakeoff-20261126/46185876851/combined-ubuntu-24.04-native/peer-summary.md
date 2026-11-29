| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 4.94x | 1.76x | 1.73x | 2.62x | 2.12x | 30/30 |
| materialize | 0.99x | 1.92x | 1.64x | 1.30x | 2.22x | 1.54x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.18x | 1.67x | 1.43x | 2.49x | 2.08x | 30/30 |
| perft_full_d3 | 1.21x | 1.62x | 1.87x | 1.61x | 2.37x | 2.36x | 30/30 |
| fen_parse | 1.10x | 1.29x | 1.36x | 1.22x | 2.07x | 1.34x | 30/30 |
| fen_write_native_ep | 0.96x | 4.12x | 9.26x | 1.66x | 27.31x | 2.00x | 30/30 |
| snapshot | 1.00x | 1.99x | 1.25x | 3.50x | 1.25x | 1.25x | 30/30 |
| san_parse_all | 0.98x | 2.04x | N/A | 4.28x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 10.19x | N/A | 2.13x | N/A | N/A | 12/12 |
| apply_children_full | 0.96x | 2.21x | 1.27x | 4.42x | 1.41x | 1.56x | 30/30 |
| make_unmake_full | 1.00x | N/A | N/A | 1.27x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.25x | 78.36x | 145.49x | 221.26x | 157.42x | 5/5 |
| chess960_materialize | 0.98x | 1.58x | 1.44x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.88x | 1.51x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.01x | 28.41x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.36x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.04x | 21.51x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.07x | 5.79x | 1.97x | 1.49x | 2.82x | 2.60x | 10/10 |
| corpus_materialize | 1.01x | 1.58x | 1.52x | 1.19x | 2.00x | 1.37x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.43x | 3.15x | 2.41x | 3.05x | 1.79x | 10/10 |
| replay_trusted_native | 0.99x | 0.93x | 1.61x | 1.94x | 2.58x | 2.91x | 9/10 |
| replay_checked_native | 0.96x | 2.32x | 1.04x | 8.06x | 7.88x | 9.41x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
