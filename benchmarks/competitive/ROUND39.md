# Round 39: exact compact board and fused near attacks

Round 34's 497/522 champion loses 13 snapshot cases, mainly to Ferrum (88 bytes versus GigaChess's 96). Ferrum's native board has a u8 halfmove counter and does not preserve Chess960 rook-square metadata. Do not truncate clocks or discard metadata.

The existing optional five-role representation derives king occupancy as the complement of the other role planes within color occupancy, retaining cached king squares and both full-state caches. Prior packing experiments degraded move performance. This round avoids packed metadata and introduces an exact fused near-attack formula:
`((KING_ATT & !((pawns & !PAWN_ATT) | knights | bishops | rooks | queens)) | (KNIGHT_ATT & knights)) & color_occupancy`.
Pawn-attacking squares are a subset of adjacent king squares; the formula preserves even malformed/multiple-king bitboards. Randomized disjoint-plane equivalence tests cover 65,536 color/square/board combinations. Both unaligned layouts assert an exact 88-byte size and pass the new test; hot-layout library suite passed 58 tests.

Models are the exact round 34 champion plus:
- kingless-fused-88: five role planes, ordinary field order, 8-byte alignment;
- kingless-fused-aligned: five role planes, original 32-byte alignment;
- kingless-fused-hot-88: hot metadata before role planes, 8-byte alignment;
- align16-control: six explicit role planes and 16-byte alignment, no semantic change.

Run unchanged native strict cases and existing snapshot-batch diagnostics on six environments per model. Preserve original strict denominator and all correctness gates. The round 38 repeat is an independent champion reference; no result is promoted without verification. All experiments remain opt-in.
