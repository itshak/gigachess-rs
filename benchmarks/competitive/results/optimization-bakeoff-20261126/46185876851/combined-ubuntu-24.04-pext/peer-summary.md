| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.04x | 4.69x | 1.96x | 1.71x | 2.58x | 2.00x | 30/30 |
| materialize | 0.92x | 2.13x | 1.62x | 1.72x | 2.61x | 1.81x | 30/30 |
| perft_bulk_d4 | 1.06x | 4.03x | 1.61x | 1.26x | 2.46x | 1.95x | 29/30 |
| perft_full_d3 | 1.15x | 1.61x | 1.83x | 1.78x | 2.23x | 1.88x | 30/30 |
| fen_parse | 1.01x | 1.29x | 1.37x | 1.16x | 1.49x | 1.27x | 30/30 |
| fen_write_native_ep | 0.96x | 4.65x | 10.15x | 1.81x | 27.65x | 2.08x | 30/30 |
| snapshot | 1.00x | 2.00x | 1.00x | 4.65x | 1.00x | 1.32x | 22/30 |
| san_parse_all | 1.12x | 1.90x | N/A | 4.24x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 9.12x | N/A | 2.16x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 2.09x | 1.33x | 3.96x | 1.32x | 1.61x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.14x | N/A | N/A | 6/6 |
| startpos | 1.01x | 1.25x | 99.22x | 184.13x | 217.21x | 196.25x | 5/5 |
| chess960_materialize | 0.99x | 1.76x | 1.66x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.00x | 2.55x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.95x | 37.90x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.68x | 1.65x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.96x | 19.00x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.15x | 5.93x | 2.20x | 1.23x | 2.71x | 2.47x | 10/10 |
| corpus_materialize | 1.02x | 1.45x | 1.31x | 1.10x | 1.79x | 1.19x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.35x | 3.05x | 2.27x | 2.94x | 1.60x | 10/10 |
| replay_trusted_native | 0.98x | 0.85x | 1.58x | 1.56x | 2.15x | 2.47x | 9/10 |
| replay_checked_native | 0.98x | 2.13x | 1.17x | 8.93x | 8.91x | 10.08x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
