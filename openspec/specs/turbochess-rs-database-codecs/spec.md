# turbochess-rs-database-codecs Specification

## Purpose
Defines the database-oriented batch codecs and hash-replay streams that
high-throughput chess databases use on top of the
core engine: movetext ↔ moves2 conversion, incremental hash replay, and
position-statistics building.

## Requirements

### Requirement: Movetext SHALL Parse to moves2 Without Heap Strings in the Loop

The system SHALL provide `parse_movetext_to_moves2(start_fen, movetext) -> Vec<u8>` that tokenizes movetext at the byte level (handling move numbers, comments `{...}`, NAGs `$n`, variations `(...)` by skipping, and result tokens), resolves each SAN token against the current position, and emits little-endian moves2 words. Invalid SAN SHALL be reported as an error unless the token is ignorable per the tolerance rules.

#### Scenario: Import parity with stored blobs
- **WHEN** movetext is parsed
- **THEN** the produced moves2 bytes are byte-identical to the stored blobs (modulo the castling re-encoding defined in `turbochess-rs-chess960`)

### Requirement: moves2 SHALL Render to SAN Movetext

The system SHALL provide `moves2_to_san_movetext(start_fen, moves2, result) -> String` decoding each word in O(1) (no legal-movegen scan), rendering conventional SAN with move numbers and check/mate suffixes, matching shakmaty's `SanPlus` rendering byte-for-byte.

#### Scenario: Rendering parity
- **WHEN** a moves2 blob is rendered and re-parsed
- **THEN** the round-trip reproduces the same moves2 blob, and the rendered SAN matches shakmaty's rendering for the same game

### Requirement: Hash Replay SHALL Use Incremental Hashes

The system SHALL provide a replay stream yielding (hash, ply) pairs for a moves2 blob (and a movetext variant), where each hash SHALL be maintained incrementally (O(1) per ply, Polyglot keys, Pseudo ep condition) rather than recomputed.

#### Scenario: Incremental parity
- **WHEN** replayed hashes are compared against from-scratch recomputation at every ply
- **THEN** they agree with 100% parity, including positions with pinned en-passant capturers (Pseudo condition includes the ep key)

### Requirement: Position Statistics SHALL Be Buildable from Game Batches

The system SHALL provide a position-statistics builder that consumes many games (moves2 slices) and aggregates per-position move counts and game samples keyed by position hash, parallelized across CPU cores.

#### Scenario: Batch statistics parity
- **WHEN** a batch of games is processed
- **THEN** per-position move counts match a sequential reference implementation and the final hashes match replay parity

### Requirement: Database Codecs SHALL Carry Null Moves End to End

The system SHALL carry the null move (`0xffff` word, `--` SAN) through every database codec: `parse_movetext_to_moves2` SHALL accept `--` and `Z0` tokens by playing the null-move path (rejecting them in check as illegal, as decided by the same fresh test); `moves2_to_san_movetext` SHALL render a `0xffff` word as `--` with no suffix and SHALL number it as one ply (the fullmove number advances only after Black passes); `replay_moves2_hashes` / `replay_movetext_hashes` SHALL dispatch `0xffff` words to the null-move path with incremental hashes maintained; `position_stats` SHALL count positions reached across null moves like any other ply.

#### Scenario: Movetext with a null parses to the marker word

- **WHEN** movetext containing `--` or `Z0` outside check is parsed
- **THEN** the emitted `moves2` stream contains `0xffff` at that ply, and a null token in check is a codec error

#### Scenario: moves2 with the marker renders as dashes and round-trips

- **WHEN** a `moves2` blob containing `0xffff` is rendered to SAN movetext and re-parsed
- **THEN** the null ply renders as `--` with no `+`/`#`, move numbering stays consistent (fullmove advances only after Black passes), and re-parsing reproduces the identical blob

#### Scenario: Hash replay stays incremental across a pass

- **WHEN** a `moves2` stream with `0xffff` is replayed for hashes
- **THEN** every yielded hash equals from-scratch recomputation at that ply, including the positions before and after the pass

### Requirement: Reachability Pruning SHALL Provide Sound Early-Exit Bounds

The system SHALL provide `ReachSignature::from_board(target)` that extracts home-rank pawn bitboards, piece counts, and pawn counts. `ReachSignature::unreachable_from(&candidate)` SHALL return `true` if any of:
- (a) a target home-rank pawn is missing from that square on the candidate board;
- (b) the candidate board has fewer pawns or fewer men than the target;
- (c) the candidate board's count of a piece type plus excess pawns is below the target's count of that type.
Pruning SHALL be sound: no legal continuation from an unreachable candidate can reach the target.

#### Scenario: Pruning soundness across legal games
- **WHEN** random legal games are played
- **THEN** no position pruned as unreachable is followed by the target position in the game's history

### Requirement: Trusted Replay SHALL Support Fast Unchecked Makes with Flow Callbacks

The system SHALL provide `replay_moves2_trusted(start, words, callback)` which executes moves using `make_move_hashed` (including `Move::NULL` dispatch) and invokes `callback(&board, ply) -> Flow`. If `Flow::Break` is returned, replay terminates early.

#### Scenario: Trusted replay matches checked play
- **WHEN** a valid `moves2` game is replayed with `replay_moves2_trusted`
- **THEN** position hashes at every ply match checked `play` byte-for-byte

#### Scenario: Position stats count across nulls

- **WHEN** a batch containing null moves is aggregated
- **THEN** per-position counts and samples match a sequential reference that plays nulls through the same path
