| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.044x | 1.020x | 1.583x |
| materialize | 0.966x | 0.893x | 1.462x |
| perft_bulk_d4 | 1.066x | 1.007x | 1.251x |
| perft_full_d3 | 1.258x | 1.047x | 1.721x |
| fen_parse | 1.028x | 1.010x | 1.113x |
| fen_write_native_ep | 0.969x | 0.940x | 2.115x |
| snapshot | 1.002x | 0.998x | 1.331x |
| san_parse_all | 1.084x | 1.031x | 1.758x |
| san_render_native | 1.000x | 0.994x | 2.103x |
| apply_children_full | 1.004x | 0.980x | 1.326x |
| make_unmake_full | 1.014x | 0.957x | 1.191x |
| startpos | 0.998x | 0.998x | 0.998x |
| chess960_materialize | 1.004x | 0.996x | 1.394x |
| chess960_perft_d3 | 1.030x | 1.027x | 1.497x |
| polyglot_key | 0.989x | 0.980x | 39.335x |
| polyglot_recompute | 1.646x | 1.300x | 1.575x |
| repetition_key | 1.087x | 0.904x | 27.128x |
| corpus_count | 1.217x | 1.133x | 1.157x |
| corpus_materialize | 0.998x | 0.993x | 1.074x |
| corpus_uci_sorted | 0.999x | 0.995x | 1.573x |
| replay_trusted_native | 1.030x | 1.011x | 0.880x |
| replay_checked_native | 0.999x | 0.993x | 1.177x |

Cold first legal move list: 0.008 ms -> 0.007 ms (1.14x).
