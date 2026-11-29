| Workload | Candidate vs baseline | Worst case | Candidate vs fastest peer |
|---|---:|---:|---:|
| count | 1.235x | 1.155x | 1.344x |
| materialize | 0.950x | 0.831x | 1.465x |
| perft_bulk_d4 | 1.327x | 1.080x | 1.263x |
| perft_full_d3 | 2.395x | 2.114x | 1.531x |
| fen_parse | 1.154x | 1.078x | 1.175x |
| fen_write_native_ep | 1.536x | 1.443x | 2.002x |
| snapshot | 2.245x | 2.216x | 1.001x |
| san_parse_all | 2.375x | 2.264x | 1.857x |
| san_render_native | 2.607x | 2.264x | 2.168x |
| apply_children_full | 3.016x | 2.756x | 1.306x |
| make_unmake_full | 1.524x | 1.427x | 1.193x |
| startpos | 105.156x | 105.156x | 1.356x |
| chess960_materialize | 1.134x | 1.006x | 1.319x |
| chess960_perft_d3 | 1.511x | 1.505x | 1.504x |
| polyglot_key | 1.040x | 0.999x | 41.654x |
| polyglot_recompute | 1.515x | 1.181x | 1.604x |
| repetition_key | 1.191x | 0.950x | 20.412x |
| corpus_count | 1.155x | 1.055x | 1.361x |
| corpus_materialize | 0.960x | 0.948x | 1.088x |
| corpus_uci_sorted | 2.508x | 2.501x | 1.505x |
| replay_trusted_native | 1.897x | 1.459x | 0.779x |
| replay_checked_native | 1.629x | 1.314x | 1.107x |

Cold first legal move list: 129.987 ms -> 0.006 ms (20561.06x).
