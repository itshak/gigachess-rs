| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.340x | 1.183x | 1.590x |
| materialize | 1.330x | 1.251x | 1.680x |
| perft_bulk_d4 | 1.403x | 1.153x | 1.234x |
| perft_full_d3 | 2.598x | 2.249x | 1.566x |
| fen_parse | 1.059x | 0.996x | 1.097x |
| fen_write_native_ep | 1.573x | 1.506x | 2.102x |
| snapshot | 1.666x | 1.660x | 1.332x |
| san_parse_all | 1.895x | 1.811x | 1.770x |
| san_render_native | 1.943x | 1.801x | 2.081x |
| apply_children_full | 2.203x | 2.070x | 1.301x |
| make_unmake_full | 1.481x | 1.358x | 1.098x |
| startpos | 147.839x | 147.839x | 0.995x |
| chess960_materialize | 1.335x | 1.260x | 1.549x |
| chess960_perft_d3 | 1.572x | 1.523x | 1.514x |
| polyglot_key | 1.017x | 0.999x | 39.923x |
| polyglot_recompute | 1.643x | 1.300x | 1.642x |
| repetition_key | 1.436x | 1.284x | 20.540x |
| corpus_count | 1.168x | 1.012x | 1.341x |
| corpus_materialize | 1.041x | 1.036x | 1.128x |
| corpus_uci_sorted | 2.423x | 2.410x | 1.554x |
| replay_trusted_native | 1.841x | 1.454x | 0.794x |
| replay_checked_native | 1.563x | 1.260x | 1.117x |

Cold first legal move list: 135.789 ms -> 0.005 ms (25703.00x).
