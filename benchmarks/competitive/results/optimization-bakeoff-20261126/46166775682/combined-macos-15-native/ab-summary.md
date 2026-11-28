| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 0.941x | 0.680x | 1.513x |
| materialize | 0.938x | 0.862x | 1.175x |
| perft_bulk_d4 | 0.995x | 0.816x | 1.287x |
| perft_full_d3 | 1.086x | 0.978x | 1.457x |
| fen_parse | 1.016x | 0.911x | 1.310x |
| fen_write_native_ep | 0.932x | 0.844x | 1.703x |
| snapshot | 0.859x | 0.652x | 0.899x |
| san_parse_all | 1.021x | 0.916x | 1.747x |
| san_render_native | 0.926x | 0.841x | 2.694x |
| apply_children_full | 0.958x | 0.759x | 1.103x |
| make_unmake_full | 0.944x | 0.803x | 1.273x |
| startpos | 1.021x | 1.021x | 1.303x |
| chess960_materialize | 0.983x | 0.839x | 1.395x |
| chess960_perft_d3 | 1.004x | 0.952x | 1.661x |
| polyglot_key | 1.046x | 0.972x | 40.531x |
| polyglot_recompute | 1.526x | 1.323x | 1.612x |
| repetition_key | 1.021x | 1.006x | 19.957x |
| corpus_count | 1.278x | 1.193x | 1.448x |
| corpus_materialize | 1.096x | 1.094x | 1.102x |
| corpus_uci_sorted | 1.182x | 1.154x | 1.346x |
| replay_trusted_native | 1.100x | 1.025x | 0.687x |
| replay_checked_native | 1.084x | 1.056x | 1.175x |

Cold first legal move list: 0.003 ms -> 0.005 ms (0.66x).
