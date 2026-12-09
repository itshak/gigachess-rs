# Board state, input and replay contract

Board96 is a portable 96-byte little-endian wire format, not native memory
transmutation. Native Board remains 96 bytes and 32-byte aligned in this
candidate. Checked Board96 construction validates masks, kings, active
castling geometry, EP, clocks and ruleset. Checked encoding validates
derived caches as well. Direct Board96Fields import computes caches instead
of trusting external hash/checker bytes. Preserve the ruleset separately
when using FEN; FEN alone cannot distinguish all Chess960 positions.

## Replay lanes

| Lane | Hash | Checkers | Clocks |
| --- | --- | --- | --- |
| play / make_move_unchecked | maintained | maintained | maintained |
| play_hashed / make_move_hashed | maintained | not maintained | maintained |
| play_checkered / make_move_checkered | not maintained | maintained | maintained |
| play_fast / make_move_fast | not maintained | not maintained | maintained |
| make_move_perft | not maintained | maintained | not maintained |

The public perft make maintains checkers; internal perft kernels may skip
that cache as well. Null transitions and paired undo must follow their documented lane.
Use matched make/undo on the same position and move. Cached lanes assume
their input caches are coherent; an incremental update is not a repair.
refresh_caches validates logical state and recomputes both derived caches;
it does not reconstruct clocks or omitted history. Use coherent checked
play when storing full positions.

Board equality is logical state (pieces, turn, active rook rights, EP,
variant, clocks), not byte equality or FIDE repetition equivalence. For
cache correctness compare zobrist against zobrist_full and the checker
mask against independently generated attackers; checked Board96 export
also validates both. Cache-skipping lanes are deliberate performance
contracts, not interchangeable state-maintaining operations.

## Public input

Square::new/from_coords require valid coordinates; try_new accepts a
raw index fallibly. Move::from_word preserves a binary word, not a
legality proof. Checked Board::play validates moves including promotion,
castling and null semantics. Trusted replay and unchecked make/undo
are for prevalidated legal sequences only. They do not promise a
meaningful position after a caller violates logical preconditions.
Use parse_fen_with_variant or checked Board96Fields for native boundaries.
Board::empty is a construction/editor value, not a playable position.
No claim of arbitrary malformed input support for trusted operations.

MoveList retains an initialized prefix internally. The public sinks
check their available capacity; warmed legal generation remains heap-free.
BMI2 execution is limited to supported CPU paths. No default Rayon
dependency; opt into parallel explicitly.
