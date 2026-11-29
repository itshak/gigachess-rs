| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.457x | 1.251x | 1.570x |
| materialize | 1.178x | 1.091x | 1.392x |
| perft_bulk_d4 | 1.617x | 1.440x | 1.453x |
| perft_full_d3 | 2.446x | 2.161x | 1.490x |
| fen_parse | 1.045x | 0.971x | 1.222x |
| fen_write_native_ep | 1.485x | 1.381x | 1.581x |
| snapshot | 1.194x | 1.167x | 0.929x |
| san_parse_all | 1.964x | 1.855x | 1.812x |
| san_render_native | 2.237x | 1.696x | 2.596x |
| apply_children_full | 1.703x | 1.446x | 1.123x |
| make_unmake_full | 1.764x | 1.594x | 1.570x |
| startpos | 110.486x | 110.486x | 1.335x |
| chess960_materialize | 1.361x | 1.264x | 1.501x |
| chess960_perft_d3 | 1.797x | 1.779x | 1.501x |
| polyglot_key | 1.082x | 1.004x | 25.977x |
| polyglot_recompute | 1.253x | 1.158x | 1.414x |
| repetition_key | 1.368x | 1.213x | 19.283x |
| corpus_count | 1.250x | 1.157x | 1.497x |
| corpus_materialize | 1.113x | 1.104x | 1.266x |
| corpus_uci_sorted | 2.586x | 2.582x | 1.472x |
| replay_trusted_native | 2.140x | 1.843x | 0.586x |
| replay_checked_native | 1.755x | 1.637x | 1.067x |

Cold first legal move list: 153.926 ms -> 0.006 ms (23809.20x).
