| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.511x | 1.238x | 1.575x |
| materialize | 1.324x | 1.148x | 1.253x |
| perft_bulk_d4 | 1.369x | 1.119x | 1.342x |
| perft_full_d3 | 2.749x | 2.446x | 1.468x |
| fen_parse | 1.233x | 1.050x | 1.308x |
| fen_write_native_ep | 1.474x | 1.149x | 1.799x |
| snapshot | 1.402x | 1.205x | 0.981x |
| san_parse_all | 1.584x | 1.311x | 1.684x |
| san_render_native | 1.798x | 1.284x | 2.697x |
| apply_children_full | 1.903x | 1.487x | 1.146x |
| make_unmake_full | 1.590x | 1.298x | 1.360x |
| startpos | 97.447x | 97.447x | 1.183x |
| chess960_materialize | 1.066x | 0.902x | 1.547x |
| chess960_perft_d3 | 1.223x | 1.066x | 1.458x |
| polyglot_key | 1.079x | 0.984x | 39.598x |
| polyglot_recompute | 1.610x | 1.500x | 1.569x |
| repetition_key | 1.212x | 1.111x | 21.129x |
| corpus_count | 1.163x | 1.011x | 1.178x |
| corpus_materialize | 1.084x | 1.026x | 1.240x |
| corpus_uci_sorted | 2.730x | 2.129x | 1.413x |
| replay_trusted_native | 2.148x | 1.754x | 0.690x |
| replay_checked_native | 1.567x | 1.541x | 1.139x |

Cold first legal move list: 123.562 ms -> 0.006 ms (21031.85x).
