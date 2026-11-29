| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.24x | 3.08x | 1.74x | 1.52x | 2.03x | 1.44x | 30/30 |
| materialize | 0.95x | 2.01x | 1.55x | 1.58x | 2.37x | 1.66x | 30/30 |
| perft_bulk_d4 | 1.33x | 3.21x | 1.71x | 1.27x | 2.13x | 1.90x | 29/30 |
| perft_full_d3 | 2.40x | 1.57x | 1.82x | 1.64x | 2.19x | 1.84x | 30/30 |
| fen_parse | 1.15x | 1.54x | 1.43x | 1.20x | 1.49x | 1.18x | 30/30 |
| fen_write_native_ep | 1.54x | 2.99x | 10.48x | 2.00x | 29.18x | 2.23x | 30/30 |
| snapshot | 2.24x | 1.75x | 1.25x | 3.25x | 1.25x | 1.00x | 28/30 |
| san_parse_all | 2.38x | 1.87x | N/A | 4.36x | N/A | N/A | 12/12 |
| san_render_native | 2.61x | 9.59x | N/A | 2.17x | N/A | N/A | 12/12 |
| apply_children_full | 3.02x | 2.06x | 1.40x | 3.99x | 1.31x | 1.48x | 30/30 |
| make_unmake_full | 1.52x | N/A | N/A | 1.19x | N/A | N/A | 6/6 |
| startpos | 105.16x | 1.36x | 57.38x | 105.20x | 124.52x | 101.22x | 5/5 |
| chess960_materialize | 1.13x | 1.56x | 1.49x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.51x | 2.14x | 1.50x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.04x | 41.65x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.51x | 1.60x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.19x | 20.41x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.16x | 4.95x | 2.48x | 1.36x | 2.51x | 3.39x | 10/10 |
| corpus_materialize | 0.96x | 1.44x | 1.34x | 1.09x | 1.74x | 1.19x | 10/10 |
| corpus_uci_sorted | 2.51x | 1.90x | 2.94x | 2.15x | 2.85x | 1.50x | 10/10 |
| replay_trusted_native | 1.90x | 0.78x | 1.49x | 1.49x | 2.00x | 1.83x | 8/10 |
| replay_checked_native | 1.63x | 2.00x | 1.11x | 8.61x | 8.51x | 9.59x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
