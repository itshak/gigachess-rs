| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.09x | 5.14x | 1.82x | 1.73x | 2.51x | 2.23x | 30/30 |
| materialize | 1.01x | 2.04x | 1.39x | 1.34x | 2.36x | 1.58x | 30/30 |
| perft_bulk_d4 | 1.09x | 4.37x | 1.71x | 1.44x | 2.43x | 2.19x | 30/30 |
| perft_full_d3 | 1.25x | 1.72x | 1.84x | 1.67x | 2.41x | 2.33x | 30/30 |
| fen_parse | 0.98x | 1.37x | 1.52x | 1.38x | 2.37x | 1.51x | 30/30 |
| fen_write_native_ep | 0.98x | 3.84x | 7.78x | 1.54x | 30.53x | 1.92x | 30/30 |
| snapshot | 1.04x | 1.84x | 1.01x | 4.10x | 1.01x | 1.01x | 27/30 |
| san_parse_all | 1.05x | 2.07x | N/A | 5.52x | N/A | N/A | 12/12 |
| san_render_native | 1.07x | 11.23x | N/A | 3.94x | N/A | N/A | 12/12 |
| apply_children_full | 1.00x | 2.29x | 1.38x | 9.42x | 1.49x | 1.64x | 30/30 |
| make_unmake_full | 1.02x | N/A | N/A | 1.34x | N/A | N/A | 6/6 |
| startpos | 0.99x | 1.24x | 78.90x | 155.42x | 241.66x | 170.50x | 5/5 |
| chess960_materialize | 1.05x | 1.58x | 1.31x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.09x | 2.90x | 1.54x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.96x | 25.99x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.33x | 1.29x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.03x | 21.52x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.12x | 5.68x | 1.95x | 1.51x | 2.62x | 2.73x | 10/10 |
| corpus_materialize | 0.97x | 1.52x | 1.23x | 1.18x | 2.01x | 1.32x | 10/10 |
| corpus_uci_sorted | 1.05x | 1.75x | 2.18x | 1.80x | 2.29x | 1.39x | 10/10 |
| replay_trusted_native | 1.13x | 0.85x | 1.61x | 2.11x | 2.70x | 3.10x | 9/10 |
| replay_checked_native | 0.93x | 2.31x | 1.06x | 8.13x | 7.97x | 9.09x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
