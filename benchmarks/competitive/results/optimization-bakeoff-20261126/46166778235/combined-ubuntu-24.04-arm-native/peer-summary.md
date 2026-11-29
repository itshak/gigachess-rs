| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.01x | 4.45x | 1.69x | 1.88x | 2.21x | 2.19x | 30/30 |
| materialize | 1.02x | 1.98x | 1.58x | 1.37x | 2.21x | 1.51x | 30/30 |
| perft_bulk_d4 | 1.04x | 4.02x | 1.63x | 1.50x | 2.10x | 2.15x | 30/30 |
| perft_full_d3 | 1.13x | 1.68x | 1.81x | 1.51x | 2.22x | 2.10x | 30/30 |
| fen_parse | 1.01x | 1.25x | 1.33x | 1.28x | 1.76x | 1.39x | 30/30 |
| fen_write_native_ep | 1.00x | 4.53x | 9.40x | 1.59x | 29.66x | 2.45x | 30/30 |
| snapshot | 1.00x | 1.09x | 0.99x | 1.47x | 0.98x | 0.95x | 16/30 |
| san_parse_all | 1.00x | 1.85x | N/A | 4.24x | N/A | N/A | 12/12 |
| san_render_native | 1.00x | 12.44x | N/A | 2.72x | N/A | N/A | 12/12 |
| apply_children_full | 0.99x | 1.25x | 1.47x | 4.02x | 1.19x | 1.20x | 30/30 |
| make_unmake_full | 0.99x | N/A | N/A | 1.56x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.30x | 76.78x | 130.23x | 171.29x | 135.40x | 5/5 |
| chess960_materialize | 1.00x | 1.70x | 1.56x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 3.02x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 0.99x | 25.63x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.30x | 1.41x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 19.10x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.09x | 4.74x | 1.83x | 1.49x | 2.16x | 2.39x | 10/10 |
| corpus_materialize | 1.00x | 1.60x | 1.53x | 1.23x | 1.92x | 1.38x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.10x | 2.93x | 2.08x | 2.85x | 1.46x | 10/10 |
| replay_trusted_native | 0.98x | 0.62x | 1.65x | 1.97x | 2.21x | 2.24x | 8/10 |
| replay_checked_native | 1.01x | 2.33x | 1.14x | 7.63x | 6.89x | 8.84x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
