| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 0.98x | 5.13x | 1.75x | 1.68x | 2.34x | 1.98x | 30/30 |
| materialize | 1.02x | 1.89x | 1.61x | 1.19x | 2.33x | 1.54x | 29/30 |
| perft_bulk_d4 | 1.03x | 4.27x | 1.57x | 1.34x | 2.04x | 2.04x | 30/30 |
| perft_full_d3 | 1.00x | 1.60x | 1.72x | 1.31x | 1.94x | 2.08x | 30/30 |
| fen_parse | 0.97x | 1.35x | 1.45x | 1.42x | 1.63x | 1.42x | 30/30 |
| fen_write_native_ep | 1.01x | 4.30x | 8.51x | 1.74x | 26.96x | 2.24x | 30/30 |
| snapshot | 1.02x | 1.84x | 1.12x | 2.37x | 1.14x | 0.95x | 25/30 |
| san_parse_all | 0.95x | 1.66x | N/A | 3.36x | N/A | N/A | 12/12 |
| san_render_native | 0.98x | 12.61x | N/A | 2.74x | N/A | N/A | 12/12 |
| apply_children_full | 1.04x | 1.21x | 1.30x | 6.10x | 1.31x | 1.32x | 27/30 |
| make_unmake_full | 0.91x | N/A | N/A | 1.33x | N/A | N/A | 6/6 |
| startpos | 1.27x | 1.18x | 75.57x | 142.20x | 184.53x | 147.55x | 5/5 |
| chess960_materialize | 0.97x | 1.62x | 1.69x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 0.90x | 2.98x | 1.60x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.97x | 36.76x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.48x | 1.57x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 0.98x | 19.75x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.24x | 6.67x | 2.34x | 1.33x | 2.51x | 2.77x | 10/10 |
| corpus_materialize | 1.11x | 1.56x | 1.50x | 1.26x | 2.07x | 1.31x | 10/10 |
| corpus_uci_sorted | 1.03x | 2.14x | 3.12x | 1.98x | 2.65x | 1.51x | 10/10 |
| replay_trusted_native | 1.06x | 0.62x | 1.63x | 1.67x | 1.76x | 1.66x | 8/10 |
| replay_checked_native | 1.04x | 2.63x | 1.32x | 10.19x | 8.84x | 11.17x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
