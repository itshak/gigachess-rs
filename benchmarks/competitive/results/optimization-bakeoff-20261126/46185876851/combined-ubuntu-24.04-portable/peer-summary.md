| Operation | Own baseline | shakmaty | cozy | ultra | chess | ferrum | Pairwise wins |
|---|---:|---:|---:|---:|---:|---:|---:|
| count | 1.06x | 3.31x | 1.72x | 1.56x | 2.18x | 1.56x | 30/30 |
| materialize | 1.01x | 2.38x | 1.97x | 1.35x | 2.54x | 1.72x | 30/30 |
| perft_bulk_d4 | 1.05x | 3.19x | 1.71x | 1.34x | 2.14x | 1.84x | 30/30 |
| perft_full_d3 | 1.24x | 1.78x | 2.08x | 1.61x | 2.45x | 2.28x | 30/30 |
| fen_parse | 0.84x | 1.35x | 1.26x | 1.08x | 1.80x | 1.09x | 30/30 |
| fen_write_native_ep | 1.01x | 2.68x | 9.65x | 1.72x | 26.33x | 2.10x | 30/30 |
| snapshot | 1.00x | 1.62x | 1.22x | 2.84x | 1.14x | 0.99x | 25/30 |
| san_parse_all | 1.00x | 2.22x | N/A | 3.87x | N/A | N/A | 12/12 |
| san_render_native | 1.08x | 10.31x | N/A | 2.18x | N/A | N/A | 12/12 |
| apply_children_full | 1.03x | 2.21x | 1.41x | 5.21x | 1.34x | 1.38x | 30/30 |
| make_unmake_full | 1.06x | N/A | N/A | 1.36x | N/A | N/A | 6/6 |
| startpos | 1.00x | 1.33x | 75.41x | 109.78x | 172.37x | 107.87x | 5/5 |
| chess960_materialize | 0.96x | 1.81x | 1.58x | N/A | N/A | N/A | 4/4 |
| chess960_perft_d3 | 1.01x | 2.44x | 1.59x | N/A | N/A | N/A | 4/4 |
| polyglot_key | 1.00x | 21.88x | N/A | N/A | N/A | N/A | 2/2 |
| polyglot_recompute | 1.23x | 1.21x | N/A | N/A | N/A | N/A | 2/2 |
| repetition_key | 1.00x | 20.82x | N/A | N/A | N/A | N/A | 2/2 |
| corpus_count | 1.08x | 3.44x | 1.92x | 1.34x | 2.21x | 2.00x | 10/10 |
| corpus_materialize | 1.01x | 2.10x | 1.85x | 1.35x | 3.10x | 1.72x | 10/10 |
| corpus_uci_sorted | 1.00x | 2.08x | 2.97x | 2.24x | 2.83x | 1.61x | 10/10 |
| replay_trusted_native | 0.95x | 1.02x | 2.05x | 2.21x | 3.24x | 2.94x | 9/10 |
| replay_checked_native | 0.98x | 2.53x | 1.13x | 6.03x | 6.87x | 7.73x | 10/10 |

Native output/state contracts may differ; N/A means unsupported or unmeasured. Ratio is geometric mean of paired throughput ratios. Pairwise wins are strict pairwise measured wins, not significance claims.
