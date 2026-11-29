| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.05x | 4.50x | 1.93x | 1.63x | 2.51x | 1.97x | 30/30 |
| materialize | 1.04x | 2.26x | 1.68x | 1.73x | 2.61x | 1.89x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.98x | 1.64x | 1.24x | 2.44x | 1.95x | 29/30 |
| perft_full_d3 | 1.24x | 1.67x | 1.96x | 1.84x | 2.43x | 2.08x | 30/30 |
| fen_parse | 1.00x | 1.51x | 1.61x | 1.16x | 1.48x | 1.27x | 30/30 |
| fen_write_native_ep | 0.99x | 5.08x | 10.29x | 2.04x | 28.26x | 2.53x | 30/30 |
| snapshot | 1.00x | 1.83x | 1.15x | 4.31x | 1.16x | 1.33x | 30/30 |
| san_parse_all | 1.01x | 1.91x | N/A | 4.45x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 9.11x | N/A | 2.16x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 2.08x | 1.31x | 3.95x | 1.31x | 1.64x | 30/30 |
| make_unmake_full | 0.95x | N/A | N/A | 1.14x | N/A | N/A | 6/6 |
| startpos | 0.89x | 1.11x | 87.77x | 158.00x | 190.38x | 173.30x | 5/5 |
| chess960_materialize | 0.94x | 1.64x | 1.62x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.54x | 1.54x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.94x | 38.48x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.63x | 1.66x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.97x | 19.08x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.22x | 6.45x | 2.45x | 1.33x | 2.95x | 2.70x | 10/10 |
| corpus_materialize | 1.00x | 1.39x | 1.30x | 1.06x | 1.70x | 1.15x | 10/10 |
| corpus_uci_sorted | 1.01x | 2.30x | 2.99x | 2.24x | 2.92x | 1.56x | 10/10 |
| replay_trusted_native | 1.03x | 0.90x | 1.65x | 1.63x | 2.25x | 2.64x | 9/10 |
| replay_checked_native | 0.95x | 2.13x | 1.15x | 8.75x | 8.38x | 9.92x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
