# Round 38: specialized ordinary transitions

The round 34 role-common-hq configuration is the control (reported 497/522 native strict wins). Round 33 archived evidence identifies trusted replay versus Shakmaty as the largest remaining deficit; snapshot copies are another recurring smaller deficit. Shakmaty's native Move::Normal supplies role and capture information and its unchecked make does not maintain GigaChess's cached Polyglot and checker values. The comparison is useful but not an equal-contract operation. Keep the original benchmark and 16-bit input intact.

Experiments build on the exact champion feature list:
- quiet-specialization: const quiet kernel specialization for pawn and knight; removes capture bookkeeping when enemy occupancy is zero.
- castle-gate: bypass rights work for non-king moves wholly outside the home ranks (standard and Chess960 rook-right squares are on home ranks).
- kernel-ep-mask: use the exact padded EP hash mask in the role-specific kernel, not just the generic path.
- kernel-combined: test all three together.
- champion-repeat: fresh same-run control.

Six platform/mode configurations, ABBA, all existing correctness tests and peer comparisons. No release-default changes. Do not adopt without test and performance evidence.
