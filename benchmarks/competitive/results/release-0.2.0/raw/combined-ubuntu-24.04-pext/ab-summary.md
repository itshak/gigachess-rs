| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.301x | 1.129x | 1.623x |
| materialize | 1.119x | 1.020x | 1.633x |
| perft_bulk_d4 | 1.382x | 1.149x | 1.252x |
| perft_full_d3 | 2.601x | 2.225x | 1.615x |
| fen_parse | 1.097x | 1.008x | 1.090x |
| fen_write_native_ep | 1.599x | 1.505x | 2.149x |
| snapshot | 2.110x | 2.108x | 1.000x |
| san_parse_all | 1.946x | 1.888x | 1.951x |
| san_render_native | 2.018x | 1.847x | 2.209x |
| apply_children_full | 2.019x | 1.888x | 1.292x |
| make_unmake_full | 1.446x | 1.315x | 1.079x |
| startpos | 183.302x | 183.302x | 1.252x |
| chess960_materialize | 1.271x | 1.242x | 1.568x |
| chess960_perft_d3 | 1.531x | 1.489x | 1.458x |
| polyglot_key | 1.028x | 0.998x | 38.771x |
| polyglot_recompute | 1.647x | 1.299x | 1.628x |
| repetition_key | 1.519x | 1.491x | 22.298x |
| corpus_count | 1.097x | 0.966x | 1.331x |
| corpus_materialize | 1.029x | 1.022x | 1.136x |
| corpus_uci_sorted | 2.534x | 2.516x | 1.538x |
| replay_trusted_native | 1.840x | 1.446x | 0.799x |
| replay_checked_native | 1.629x | 1.299x | 1.048x |

Cold first legal move list: 0.971 ms -> 0.005 ms (193.25x).
