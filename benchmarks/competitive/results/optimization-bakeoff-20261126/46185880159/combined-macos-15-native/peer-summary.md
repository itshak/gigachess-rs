| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 5.18x | 1.77x | 1.84x | 2.34x | 2.07x | 30/30 |
| materialize | 1.01x | 1.91x | 1.46x | 1.09x | 2.25x | 1.36x | 28/30 |
| perft_bulk_d4 | 1.06x | 4.40x | 1.63x | 1.34x | 2.04x | 2.01x | 30/30 |
| perft_full_d3 | 1.14x | 1.78x | 1.92x | 1.52x | 2.16x | 2.18x | 30/30 |
| fen_parse | 1.01x | 1.31x | 1.39x | 1.33x | 1.67x | 1.61x | 30/30 |
| fen_write_native_ep | 1.06x | 4.25x | 8.82x | 1.73x | 27.92x | 2.20x | 30/30 |
| snapshot | 1.00x | 1.70x | 1.14x | 2.43x | 1.11x | 1.00x | 26/30 |
| san_parse_all | 1.01x | 1.78x | N/A | 3.93x | N/A | N/A | 12/12 |
| san_render_native | 0.94x | 12.03x | N/A | 2.70x | N/A | N/A | 12/12 |
| apply_children_full | 0.93x | 1.11x | 1.18x | 5.27x | 1.12x | 1.26x | 27/30 |
| make_unmake_full | 0.98x | N/A | N/A | 1.24x | N/A | N/A | 5/6 |
| startpos | 0.61x | 1.06x | 48.76x | 106.11x | 118.27x | 103.41x | 5/5 |
| chess960_materialize | 0.98x | 1.77x | 1.52x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 3.39x | 1.46x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.96x | 42.40x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.55x | 1.58x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.06x | 20.73x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.03x | 6.21x | 2.02x | 1.23x | 2.48x | 2.69x | 9/10 |
| corpus_materialize | 1.04x | 1.50x | 1.37x | 1.08x | 1.96x | 1.24x | 10/10 |
| corpus_uci_sorted | 0.97x | 1.75x | 2.48x | 1.89x | 2.33x | 1.41x | 10/10 |
| replay_trusted_native | 1.07x | 0.69x | 1.95x | 1.80x | 1.92x | 2.13x | 8/10 |
| replay_checked_native | 1.10x | 2.66x | 1.31x | 9.98x | 8.58x | 10.99x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
