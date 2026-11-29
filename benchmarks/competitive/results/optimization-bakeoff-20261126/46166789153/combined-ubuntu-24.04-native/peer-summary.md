| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 4.46x | 1.94x | 1.62x | 2.50x | 1.99x | 30/30 |
| materialize | 0.99x | 2.20x | 1.68x | 1.75x | 2.61x | 1.93x | 30/30 |
| perft_bulk_d4 | 1.05x | 3.91x | 1.60x | 1.22x | 2.42x | 1.94x | 29/30 |
| perft_full_d3 | 1.10x | 1.49x | 1.75x | 1.65x | 2.18x | 1.84x | 30/30 |
| fen_parse | 0.98x | 1.37x | 1.30x | 1.14x | 1.44x | 1.28x | 30/30 |
| fen_write_native_ep | 0.98x | 4.52x | 9.76x | 1.86x | 28.93x | 2.47x | 30/30 |
| snapshot | 0.55x | 1.34x | 1.08x | 2.28x | 1.08x | 1.00x | 26/30 |
| san_parse_all | 1.03x | 1.95x | N/A | 4.35x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 9.00x | N/A | 2.17x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 2.02x | 1.29x | 3.88x | 1.28x | 1.62x | 30/30 |
| make_unmake_full | 0.95x | N/A | N/A | 1.14x | N/A | N/A | 6/6 |
| startpos | 0.69x | 1.16x | 61.29x | 117.41x | 134.62x | 127.27x | 5/5 |
| chess960_materialize | 0.98x | 1.82x | 1.73x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.53x | 1.54x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.14x | 39.38x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.63x | 1.63x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.05x | 19.18x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 5.73x | 2.15x | 1.18x | 2.61x | 2.42x | 10/10 |
| corpus_materialize | 1.02x | 1.41x | 1.31x | 1.06x | 1.72x | 1.18x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.25x | 2.98x | 2.23x | 2.93x | 1.55x | 10/10 |
| replay_trusted_native | 0.95x | 0.82x | 1.50x | 1.47x | 2.09x | 2.44x | 9/10 |
| replay_checked_native | 0.92x | 1.98x | 1.08x | 8.27x | 7.99x | 9.54x | 9/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
