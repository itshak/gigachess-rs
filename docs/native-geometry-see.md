# Native geometry and local exchange queries (experimental)
Baseline: fdd65da2f44cd65798faf22341f8a1ae47d26976 (0.3.1, null-move numbering correction).
No changes to Board96 or moves2. All squares use a1=0; Role order P,N,B,R,Q,K.
## Geometry
- `geometry::attacks_from`: hypothetical piece attacks, including first occupied endpoint.
- `geometric_attackers`, `attacker_counts`, `defenders`: ignore pins and turn. Counts are in Role order; defenders of an empty target are zero, so query an explicit color instead.
- `attackers_with_occupancy`: original board identities with occupancy changes; masks removed pieces; added blockers do not become attackers.
- `legal_capture_origins`: actual legal captures for board.turn(), including EP. Not a definition of legal defence of a friendly piece, and not a list of quiet moves. Use Board::is_legal for actual moves.
- `between`/ `line`: existing tables, zero for identical or unaligned squares.
- `absolute_pins`: orthogonal and diagonal masks relative to the selected king, independent of turn.
- `xray_from`/ `xray_attackers`: difference after explicit removal of blockers. `single_blocker_lines`: generic slider-blocker-target triples; at most 8.
- `newly_uncovered_attackers`/ `newly_uncovered_checkers`: compare before and after, reporting stationary same-color/same-role attackers newly hitting the same target square. For checks the target is the after-position king square. No claim of move causality when arbitrary positions are compared.

Relative pins and skewers are the same geometric line relation with different value/ownership interpretations. Search clients choose these rules, including whether the nearer piece is more valuable. Do not place tactical or database classifiers in the core.

Example: `geometry::single_blocker_lines(board, target, attacker_color)`; filter triples by blocker and target role/color. For a discovered attack during replay, retain the previous Board and compare the current Board via `newly_uncovered_attackers`.
## SEE
`see::evaluate(board, mv, MaterialValues::default(), ExchangeMode::Legal)` returns Option<i32> in caller-defined material units. Default P=100 N=320 B=330 R=500 Q=900. All values are nonnegative u16, king is never a material victim. `evaluate_square` chooses the best admissible initial capture to the square; None means no such capture, not zero. A negative result is a material deficit in this target-only model.
Both sides may decline further recaptures; a first move is forced. All available recapture origins and promotions are considered, with alpha-beta pruning. Pins and check evasion constrain legal mode. Geometric mode ignores king safety for non-king moves but king captures always require a geometrically safe destination. Kings cannot be captured. Occupancy and attacker identities are updated at each capture; en passant removes its off-target victim. Quiet moves (including quiet promotions), castling and null moves are not SEE inputs. After the first capture, all captures land on the same occupied target, so further en passant cannot occur.
The option to stop is modeled even in check: mate, forced evasions elsewhere, positional compensation and tactics away from the target are outside the model. No engine-evaluation or sacrifice-soundness claims. The exact target-local tree can have variable runtime; measure pathological branching before choosing it in latency-sensitive search paths. `evaluate_at_least(board, mv, values, mode, threshold)` returns Option<bool>, using a null-window exchange tree without computing the full exact value. It agrees with exact-score comparison, including thresholds outside the score range. On the local 1,010-capture replay fixture, exact comparison against zero took 132.54 µs per batch and null-window comparison 100.27 µs, with identical result checksums (24.4% lower latency, 1.32× faster). Cross-platform measurements are required before final performance acceptance.
## Cross-language
Rust is first. JS already has attackersTo, rookAttacks, bishopAttacks, queenAttacks, knightAttacks, kingAttacks, pawnAttacks, between, lineRay and a native Board96 representation. Port wrappers using those primitives and implement the same local exchange semantics using native JS bitboards. Swift is already a Rust C-ABI wrapper (gigachess-ffi currently pins 0.3.1); expose thin FFI wrappers with caller-owned buffers for line triples and explicit validity/status for optional SEE results, then map into Swift value types. No independent Swift exchange engine is required. Neither needs a wire-format change.

Shared conformance fixtures: tests/data/native-geometry-v1.tsv and tests/data/native-geometry-see-v1.tsv. These use FEN, canonical a1=0 bitboards and moves2 words, explicit color names and expected outcomes for both exchange modes. Port these unchanged; account for any JS color enum representation differences at the boundary. No JS/Swift production API changes are included in this Rust candidate. Avoid exposing a subtly different SEE approximation under the same name.
## Qualification and release
Candidate is experimental until six-platform independent tests, existing regression suites and pinned paired ABBA measurements are accepted. New primitive timings are absolute (the baseline lacks the API). Existing workloads are identical baseline/candidate. No performance claim until results are available. After downstream API review and owner approval, merge then publish a new additive feature release (recommended 0.4.0, owner decides), update pinned downstream dependencies, then qualify and release JS/Swift counterparts separately if needed.

## Downstream integration examples

```rust
use gigachess::{Board, Color, Move, Role, Square, geometry, see};

fn attack_filter(board: &Board, target: Square, color: Color) -> bool {
    geometry::attacker_counts(board, target, color)[Role::Knight.index()] >= 2
}

fn materially_nonnegative_capture(board: &Board, mv: Move) -> bool {
    see::evaluate_at_least(
        board, mv, see::MaterialValues::default(), see::ExchangeMode::Legal, 0
    ) == Some(true)
}

fn line_motif_candidates(board: &Board, target: Square, color: Color) {
    for relation in geometry::single_blocker_lines(board, target, color) {
        let _near = board.piece_at(relation.blocker);
        let _far = board.piece_at(relation.target);
        // Downstream matcher chooses ownership, value and motif conditions.
    }
}
```

A database planner can run cheap occupancy/metadata/geometry filters before invoking SEE on surviving candidates. Do not call SEE at every ply when the query does not require exchange analysis. A legal-capture result only refers to the current side to move; a geometric count can refer to either side at any position.

## Explicit ruleset identity

`fen::parse_fen_with_variant(fen, Variant::Chess960)` and
`Board::with_variant(Variant::Standard)` construct a validated, explicitly
identified playable Board96. `Board::variant()` reads the existing variant bit.
Use these at import, custom-start and query boundaries. The legacy FEN parser
is unchanged; it infers from castling geometry and cannot recover history from
a castling-free FEN. Explicit Standard accepts conventional active rights even
if the *other* king has moved; it rejects nonstandard active rook/king geometry.
Both explicit variants validate the full playable Board96 invariants.

Board96 byte 78 is unchanged (0 Standard, 1 Chess960). Ordinary moves, null
moves, undo, and binary round trips preserve the bit. FEN text does not encode
variant identity, so retain the variant alongside FEN or store Board96.
Canonical moves2 still encodes castling as king-origin to original rook-origin.
Neither Polyglot nor repetition hash includes variant identity. Do not change
these keys or assume a hash alone is an exact position key. For a
variant-sensitive exact database query, compare the explicit variant, piece
placement, turn, active castling rook squares, and legal EP availability
under the existing shared identity contract. Clocks belong to full snapshots,
not repetition identity. Do not infer a game's starting variant from a later
position. The owner/importer must supply authoritative metadata when available.

```rust
use gigachess::{fen::parse_fen_with_variant, Board, Variant};
let fen = "4k3/8/8/8/8/8/8/4K3 w - - 0 1";
let standard = parse_fen_with_variant(fen, Variant::Standard).unwrap();
let frc = parse_fen_with_variant(fen, Variant::Chess960).unwrap();
assert_eq!(standard.repetition_key(), frc.repetition_key());
assert_ne!(standard.variant(), frc.variant());
assert_eq!(Board::from_board96(&frc.to_board96().unwrap()).unwrap().variant(), Variant::Chess960);
```

## Native move facts

`move_event::MoveEvent::legal` validates a move before describing it.
`pseudo_legal` uses the native pseudo-legal contract (castling already
checks path safety; null is structurally accepted even in check).
`from_validated` is for a prevalidated moves2 stream: no move generation,
board reconstruction or safety recheck. It is not an untrusted input
validator. All return Option; the caller must distinguish failed validation
from a valid `MoveAction::Null`.

`MoveEvent::encoded` retains the wire word; `side` is the mover.
`MoveAction::Piece` supplies the original colored piece, actual source and
destination, resulting role, captured piece with its original square, and
optional rook endpoints. A promotion changes resulting_role; en passant's
captured square differs from destination. Castling endpoints use c/g and d/f
even for stationary pieces or swaps. Null has no mover piece, source,
destination or material change; the existing analysis pass API owns clocks,
turn and EP. No database scopes, annotations, motif classifications or replay
policy are embedded here.

Use a pre-move Board during trusted replay and call `from_validated` only
when predicates require move facts. For checked input use `legal`.
Use after-board `checkers_bb` for checks and double checks. This replaces
downstream occupancy-difference capture decoding without assuming the encoded
castling destination is the king's destination.

### Pinner and quiet move examples

To find an absolute pinner, filter
`single_blocker_lines(board, board.king_square(color), color.other())`
to blockers of the king's color. The slider is the pinner, blocker is the
pinned piece; absolute_pins provides the orthogonal/diagonal masks.

For quiet-move destination exposure, copy the 96-byte board, play the legal
move and call evaluate_square on the actual moved piece destination from the
event. For example Nc1-d3 in
`4k3/8/8/8/4p3/8/8/2N1K3 w - - 0 1` leaves a knight that Black can
capture for +320 with default values. This is a local material test, not a
proof of safety elsewhere. For castling choose the actual king or rook
destination as appropriate, and skip null actions.

For pawn-unit thresholds with equal-valued minor pieces pass
`MaterialValues { pawn: 1, knight: 3, bishop: 3, rook: 5, queen: 9 }`.
The default scale distinguishes bishops and knights by 10. Set explicit
threshold semantics, including whether zero is accepted.

Portable fixtures: tests/data/explicit-variant-v1.tsv and
tests/data/move-event-v1.tsv. JS already supports explicit true through
Board96.fromFen(fen,true); an explicit Standard override must validate active
castling geometry, not reject merely because legacy inference returned true.
Swift can expose explicit variant through its Rust FFI or existing checked
Board96 payload constructor. No wire bump is required.

## Additive pre-publication primitives (0.4.1 candidate)

`Board::legal_en_passant()` returns the stored target only if at least
one legal capture exists. It reuses the repetition-key legality path,
not a full legal move list. Polyglot, Board96 and moves2 remain unchanged.

`see::evaluate_square_at_least` uses the same initial capture candidates,
promotion choices, modes and threshold semantics as exact square SEE.
None is no admissible capture, Some(false) is an admissible exchange below
the requested threshold. It stops once any candidate meets the threshold.


## Canonical before/after facts (ChessDB 0.2)

ChessDB's MoveEventRef borrows the before/after boards and owns transport
demand, provenance and sequence semantics. GigaChess MoveEvent is the single
chess action representation. No extra action API is needed. Promotion is
mover.role != resulting_role; en passant has a captured square distinct
from the actual destination; castling exposes actual rook endpoints; null
is a separate action. Use the full-state/checkered after-board:

```rust
let checkers = after.checkers_bb();
let check = checkers != 0;
let double_check = checkers.count_ones() >= 2;
// Generate/count only if mate or stalemate is requested.
let no_reply = after.count_legal_moves() == 0;
let mate = check && no_reply;
let stalemate = !check && no_reply;
```

Null is an analysis action, not a legal ordinary reply and not part of
count_legal_moves. The caller decides event eligibility. Never inspect
stale cached checkers after a fast/hash-only make. These are board facts,
not a claim about termination rules, repetition, clocks or database records.
The scalar pseudo-legal predicate permits pinned EP; pseudo-legal list
generation filters EP king safety. Legal validation rejects pinned EP.
