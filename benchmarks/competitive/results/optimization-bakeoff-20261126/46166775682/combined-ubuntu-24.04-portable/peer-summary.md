| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.02x | 1.74x | 1.52x | 2.03x | 1.49x | 30/30 |
| materialize | 0.93x | 2.23x | 1.77x | 1.84x | 2.61x | 1.95x | 30/30 |
| perft_bulk_d4 | 1.07x | 3.22x | 1.70x | 1.26x | 2.11x | 1.93x | 29/30 |
| perft_full_d3 | 1.17x | 1.59x | 1.83x | 1.65x | 2.21x | 2.15x | 30/30 |
| fen_parse | 1.01x | 1.55x | 1.50x | 1.23x | 1.55x | 1.27x | 30/30 |
| fen_write_native_ep | 1.00x | 2.98x | 9.83x | 1.92x | 26.80x | 2.57x | 30/30 |
| snapshot | 1.00x | 1.75x | 1.25x | 3.25x | 1.25x | 1.00x | 26/30 |
| san_parse_all | 1.01x | 1.94x | N/A | 4.54x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 9.25x | N/A | 2.16x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 2.16x | 1.46x | 4.38x | 1.36x | 1.54x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.27x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.35x | 57.00x | 111.48x | 127.12x | 112.13x | 5/5 |
| chess960_materialize | 0.99x | 1.84x | 1.84x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.15x | 1.52x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 42.72x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.59x | 1.61x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.88x | 21.52x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 4.90x | 2.47x | 1.35x | 2.49x | 3.42x | 10/10 |
| corpus_materialize | 0.99x | 1.50x | 1.40x | 1.13x | 1.82x | 1.23x | 10/10 |
| corpus_uci_sorted | 0.99x | 1.95x | 2.91x | 2.19x | 2.88x | 1.56x | 10/10 |
| replay_trusted_native | 1.00x | 0.93x | 1.68x | 1.64x | 2.32x | 2.12x | 9/10 |
| replay_checked_native | 0.99x | 2.08x | 1.14x | 8.86x | 8.78x | 9.88x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
