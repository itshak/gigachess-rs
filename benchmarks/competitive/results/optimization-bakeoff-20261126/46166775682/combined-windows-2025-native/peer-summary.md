| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.54x | 1.91x | 1.66x | 2.35x | 2.00x | 30/30 |
| materialize | 0.97x | 2.15x | 1.41x | 1.60x | 2.51x | 1.63x | 30/30 |
| perft_bulk_d4 | 1.03x | 4.07x | 1.60x | 1.24x | 2.19x | 1.96x | 29/30 |
| perft_full_d3 | 1.17x | 1.67x | 1.96x | 1.78x | 2.40x | 2.08x | 30/30 |
| fen_parse | 1.12x | 1.32x | 1.43x | 1.31x | 1.78x | 1.36x | 30/30 |
| fen_write_native_ep | 0.99x | 3.98x | 8.18x | 1.62x | 29.75x | 2.13x | 30/30 |
| snapshot | 0.86x | 2.03x | 0.98x | 4.74x | 1.02x | 1.04x | 24/30 |
| san_parse_all | 1.05x | 1.74x | N/A | 5.48x | N/A | N/A | 12/12 |
| san_render_native | 0.99x | 9.65x | N/A | 4.14x | N/A | N/A | 12/12 |
| apply_children_full | 0.97x | 2.04x | 1.36x | 10.76x | 1.37x | 1.63x | 30/30 |
| make_unmake_full | 0.96x | N/A | N/A | 1.23x | N/A | N/A | 6/6 |
| startpos | 1.01x | 1.00x | 78.48x | 155.54x | 217.09x | 160.27x | 4/5 |
| chess960_materialize | 0.96x | 1.56x | 1.43x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.96x | 2.48x | 1.45x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.02x | 43.32x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.40x | 1.48x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 33.84x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.18x | 5.75x | 2.26x | 1.15x | 2.48x | 2.48x | 10/10 |
| corpus_materialize | 0.98x | 1.38x | 1.23x | 1.06x | 1.74x | 1.22x | 10/10 |
| corpus_uci_sorted | 0.96x | 1.81x | 2.14x | 1.90x | 2.23x | 1.49x | 10/10 |
| replay_trusted_native | 1.03x | 0.90x | 1.89x | 1.76x | 2.40x | 2.63x | 9/10 |
| replay_checked_native | 0.90x | 2.10x | 1.08x | 8.08x | 7.81x | 9.40x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
