| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.05x | 1.77x | 1.52x | 2.05x | 1.45x | 30/30 |
| materialize | 1.00x | 2.42x | 1.97x | 1.86x | 2.96x | 2.03x | 30/30 |
| perft_bulk_d4 | 1.07x | 3.21x | 1.71x | 1.27x | 2.12x | 1.90x | 30/30 |
| perft_full_d3 | 1.16x | 1.59x | 1.86x | 1.66x | 2.20x | 1.85x | 30/30 |
| fen_parse | 0.92x | 1.59x | 1.30x | 1.08x | 1.37x | 1.11x | 30/30 |
| fen_write_native_ep | 1.00x | 3.11x | 10.22x | 1.94x | 28.30x | 2.39x | 30/30 |
| snapshot | 1.00x | 1.75x | 1.25x | 3.25x | 1.25x | 1.00x | 29/30 |
| san_parse_all | 0.99x | 1.93x | N/A | 4.43x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.21x | N/A | 2.15x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 2.07x | 1.40x | 3.95x | 1.30x | 1.48x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.20x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.36x | 62.11x | 106.42x | 123.90x | 105.44x | 5/5 |
| chess960_materialize | 0.98x | 1.81x | 1.78x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.15x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 41.67x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.61x | 1.55x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.04x | 24.27x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.14x | 4.85x | 2.47x | 1.34x | 2.49x | 3.34x | 10/10 |
| corpus_materialize | 1.01x | 1.51x | 1.41x | 1.16x | 1.87x | 1.26x | 10/10 |
| corpus_uci_sorted | 1.00x | 1.97x | 3.05x | 2.27x | 2.97x | 1.54x | 10/10 |
| replay_trusted_native | 1.02x | 0.93x | 1.76x | 1.68x | 2.32x | 2.15x | 9/10 |
| replay_checked_native | 1.01x | 2.11x | 1.19x | 9.05x | 8.89x | 10.09x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
