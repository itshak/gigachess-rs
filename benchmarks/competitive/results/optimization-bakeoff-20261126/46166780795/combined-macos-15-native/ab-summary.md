| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.067x | 0.901x | 1.566x |
| materialize | 0.911x | 0.709x | 1.059x |
| perft_bulk_d4 | 1.074x | 0.957x | 1.316x |
| perft_full_d3 | 1.148x | 1.069x | 1.489x |
| fen_parse | 1.077x | 0.844x | 1.209x |
| fen_write_native_ep | 1.006x | 0.705x | 1.719x |
| snapshot | 1.031x | 0.907x | 0.971x |
| san_parse_all | 1.012x | 0.756x | 1.703x |
| san_render_native | 1.191x | 0.931x | 3.133x |
| apply_children_full | 1.023x | 0.918x | 1.101x |
| make_unmake_full | 0.940x | 0.606x | 1.258x |
| startpos | 1.030x | 1.030x | 1.194x |
| chess960_materialize | 0.965x | 0.935x | 1.526x |
| chess960_perft_d3 | 1.007x | 0.922x | 1.502x |
| polyglot_key | 0.935x | 0.863x | 35.452x |
| polyglot_recompute | 1.491x | 1.212x | 1.575x |
| repetition_key | 1.038x | 0.917x | 21.777x |
| corpus_count | 1.148x | 1.145x | 1.638x |
| corpus_materialize | 1.211x | 1.068x | 1.196x |
| corpus_uci_sorted | 0.974x | 0.900x | 1.249x |
| replay_trusted_native | 1.182x | 1.079x | 0.683x |
| replay_checked_native | 1.035x | 1.021x | 1.271x |

Cold first legal move list: 0.005 ms -> 0.006 ms (0.82x).
