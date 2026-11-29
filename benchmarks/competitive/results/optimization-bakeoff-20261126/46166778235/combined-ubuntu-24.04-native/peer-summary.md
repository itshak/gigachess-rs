| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 4.50x | 1.93x | 1.64x | 2.51x | 1.98x | 30/30 |
| materialize | 1.07x | 2.21x | 1.69x | 1.75x | 2.62x | 1.91x | 30/30 |
| perft_bulk_d4 | 1.06x | 3.99x | 1.63x | 1.24x | 2.44x | 1.96x | 29/30 |
| perft_full_d3 | 1.24x | 1.67x | 1.98x | 1.85x | 2.42x | 2.08x | 30/30 |
| fen_parse | 1.00x | 1.50x | 1.37x | 1.20x | 1.53x | 1.16x | 30/30 |
| fen_write_native_ep | 0.99x | 4.54x | 9.82x | 2.04x | 28.01x | 2.49x | 30/30 |
| snapshot | 1.00x | 1.82x | 1.15x | 4.31x | 1.15x | 1.33x | 30/30 |
| san_parse_all | 1.01x | 1.92x | N/A | 4.45x | N/A | N/A | 12/12 |
| san_render_native | 1.01x | 9.11x | N/A | 2.13x | N/A | N/A | 12/12 |
| apply_children_full | 1.01x | 2.13x | 1.35x | 4.12x | 1.35x | 1.70x | 30/30 |
| make_unmake_full | 0.98x | N/A | N/A | 1.16x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.12x | 88.03x | 162.63x | 197.96x | 161.62x | 5/5 |
| chess960_materialize | 1.06x | 1.72x | 1.68x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.02x | 2.53x | 1.53x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.05x | 40.90x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.62x | 1.67x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.03x | 20.29x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.23x | 6.44x | 2.46x | 1.33x | 2.95x | 2.71x | 10/10 |
| corpus_materialize | 1.01x | 1.39x | 1.30x | 1.07x | 1.70x | 1.16x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.24x | 2.87x | 2.22x | 2.84x | 1.56x | 10/10 |
| replay_trusted_native | 1.01x | 0.87x | 1.62x | 1.60x | 2.20x | 2.58x | 9/10 |
| replay_checked_native | 1.01x | 2.16x | 1.16x | 9.27x | 8.95x | 10.47x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
