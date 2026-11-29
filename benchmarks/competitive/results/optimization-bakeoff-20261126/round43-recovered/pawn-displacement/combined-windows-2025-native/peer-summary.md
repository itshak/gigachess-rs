| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.09x | 5.22x | 1.81x | 1.70x | 2.60x | 2.21x | 30/30 |
| materialize | 1.04x | 2.10x | 1.41x | 1.20x | 2.45x | 1.52x | 30/30 |
| perft_bulk_d4 | 1.05x | 4.36x | 1.63x | 1.32x | 2.48x | 2.29x | 30/30 |
| perft_full_d3 | 1.39x | 1.80x | 1.94x | 1.63x | 2.56x | 2.60x | 30/30 |
| fen_parse | 1.12x | 1.36x | 1.57x | 1.55x | 2.14x | 1.58x | 30/30 |
| fen_write_native_ep | 0.97x | 3.40x | 6.84x | 1.41x | 29.36x | 1.90x | 30/30 |
| snapshot | 1.04x | 2.54x | 1.51x | 4.58x | 1.52x | 1.52x | 30/30 |
| san_parse_all | 1.01x | 1.96x | N/A | 4.60x | N/A | N/A | 12/12 |
| san_render_native | 1.02x | 11.56x | N/A | 4.15x | N/A | N/A | 12/12 |
| apply_children_full | 0.95x | 1.78x | 1.31x | 8.34x | 1.33x | 1.81x | 30/30 |
| make_unmake_full | 0.91x | N/A | N/A | 1.13x | N/A | N/A | 5/6 |
| startpos | 1.05x | 1.00x | 70.97x | 137.80x | 184.80x | 145.52x | 4/5 |
| chess960_materialize | 1.03x | 1.68x | 1.46x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.95x | 1.49x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.96x | 33.39x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.58x | 1.48x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.20x | 27.44x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.13x | 6.41x | 1.92x | 1.28x | 2.49x | 2.38x | 9/10 |
| corpus_materialize | 1.04x | 1.66x | 1.27x | 1.09x | 2.22x | 1.36x | 10/10 |
| corpus_uci_sorted | 1.02x | 1.64x | 1.99x | 1.78x | 1.90x | 1.37x | 10/10 |
| replay_trusted_native | 0.93x | 0.66x | 1.30x | 1.58x | 2.33x | 2.89x | 9/10 |
| replay_checked_native | 0.97x | 2.43x | 1.13x | 8.83x | 8.66x | 10.72x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
