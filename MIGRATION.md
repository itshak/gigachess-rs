# Upgrading from 0.5.1 to 0.6.0

0.6.0 is an additive minor release. Existing 0.5.x callers, `Board96` v1
snapshots, and canonical 16-bit `moves2` streams require no changes or
re-indexing.

- To adopt the new independently authored fused forward replay and move-event
  facilities, enable the optional `replay-foundation` feature in `Cargo.toml`:
  `gigachess = { version = "0.6.0", default-features = false, features = ["replay-foundation"] }`.
- Fast replay lanes retain the existing stale-cache contract: call
  `refresh_caches()` before requiring coherent Polyglot hashes or cached
  checkers, or use `replay_full`.
- `ValidatedReplayStart` and certified replay tokens bind live borrows only;
  drivers remain responsible for snapshot/generation identity and native
  physical validation.

---

# Upgrading from 0.4.1 to 0.5.0

This is a breaking Rust API/feature release; existing valid Board96 v1
and moves2 data do not need conversion or re-indexing.

| Before | After |
| --- | --- |
| Square(12) | Square::new(12) |
| square.0 | square.index() (usize; narrow explicitly if needed) |
| untrusted raw square | Square::try_new(raw) |
| direct MoveList buffer / length | new, clear, len, as_slice, into_arrayvec |
| default Rayon batch processing | features = ["parallel"] |
| std, simd, bitflags flags | remove (std library, no such features) |
| Board equality as cache oracle | compare hash/checkers or checked Board96 too |

Checked constructors panic on invalid coordinates; try_new returns None.
The unchecked replay routines still require validated input and coherent
starting state. Explicitly refresh_caches when switching from a lean lane
to a coherent full-state lane. It does not repair omitted perft clocks.
See [cache contract](docs/cache-contract.md).

Native replay lengths, position-statistics witness indices and hash-stream
ply numbers now use usize instead of u32. Convert fallibly only at an
external wire boundary. The optional game witness is now read through
MoveStats::sample_game() rather than a public field; its internal one-based
nonzero index avoids the extra word required by Option<usize>. Construct
empty statistics with Default; aggregation owns the witness invariant.
The Board96 and moves2 formats are unchanged.
New native start entry points replay_moves2_stream_from and
position_stats_from avoid reconstructing FEN for typed starts.

Check crates.io for published versions; use version-matched documentation.

# Upgrading from 0.4.0 to 0.4.1

No Board96 or moves2 conversion, API removal, or re-index is required.
Replace downstream legal-EP reconstruction with `Board::legal_en_passant()`
when comparing exact positions or repetition identity. Use
`see::evaluate_square_at_least()` for threshold-only square predicates;
its `Option<bool>` distinguishes inadmissibility from a failed threshold.
The existing material and legality conventions remain unchanged.
See [native geometry and SEE](docs/native-geometry-see.md).

# Upgrading from 0.3.1 to 0.4.0

This release adds the opt-in geometry and see modules. Existing public APIs, the 96-byte Board96 v1 payload, moves2 encoding, Zobrist keys, null-move clocks and database formats are unchanged. No migration or re-index is required for valid 0.3.1 data.

Use geometric attackers for attack/defence geometry independent of turn; use legal_capture_origins only for actual captures of the current side. SEE's Option distinguishes inadmissible captures from a zero score. Use evaluate_at_least for threshold-only decisions. See docs/native-geometry-see.md for detailed semantics and limitations.

Explicit variant construction is additive. Existing FEN-only imports may have inferred the wrong identity, especially in castling-free Chess960. Recover it only from authoritative record metadata; never guess from piece placement. Board96 v1 already stores the bit and no migration is required for correctly identified positions. Exact variant-sensitive queries must include this bit separately from the unchanged position hashes. Replace downstream move-event reconstruction with move_event::MoveEvent::from_validated where the input has already been validated.

The prior 0.3.1 correction to null-move clocks still applies if migrating from an earlier version.

# Upgrading from 0.2.0 to 0.2.1

The native Board remains 96 bytes and 32-byte aligned. Use
`Board::to_board96()`, `Board::encode_board96_into(&mut bytes)` and
`Board::from_board96(&bytes)` for the portable, checked 96-byte little-endian
Board96 v1 format shared with JavaScript 0.7.0. The format is not a
transmute of native memory. Use `Board::from_board96_fields` for direct
logical field import. All codec methods reject invalid state.

Clocks saturate at u16 limits; undo restores the exact pre-move clocks.
Moves2 and valid stored game encodings remain unchanged. Existing
database-specific compact encodings can be decoded into native fields.
Chess960 castling and X-FEN interpretation use canonical rook origins.
See the repository Board96 report for correctness and performance evidence.

# Upgrading from 0.1.11 to 0.2.0

The packed moves2 wire format and Polyglot/FIDE key algorithms remain unchanged.
No re-encoding is required for valid 0.1.11 data. Checked playback now rejects
reserved promotion values and promotion bits on non-pawn moves rather than
accepting malformed aliases. Trusted replay requires prevalidated input and
now maintains both cached checkers and incremental hashes throughout.
The `Board` internal size/alignment can change; do not persist native memory
images or assume its layout. Use FEN and moves2 at storage boundaries.

The following sections describe the older Chess960 migration and do not
introduce a new v0.2.0 data migration.

# MIGRATION: GigaChess Chess960 / Hashing / Codec Changes

This release intentionally breaks three stored-data contracts (project
directive: no compatibility modes — switch outright; see
[ADR-003](openspec/adr/003-chess960-castling-hashing-and-breaking-encodings.md)).
Every affected consumer needs a **one-time migration**; all procedures are
position-aware and streaming-friendly.

| Change | Affects | Effort |
|---|---|---|
| 1. En-passant hash condition pinned to Pseudo (Polyglot) | stored Zobrist indexes | rare positions only |
| 2. Castling hash keys switched to per (color, rook file) | stored Zobrist indexes (Chess960 only) | Chess960 data only |
| 3. moves2 castling words re-encoded king-from → rook-square | stored moves2 blobs with castling moves | one pass over blobs |
| 4. `Board` is now `Copy`; `pseudo_legal_moves()` added | engine-style consumers | compile-time |

---

## 1. En-passant Zobrist semantics: Legal vs. Pseudo-Legal

`shakmaty`'s default `EnPassantMode::Legal` zeroes the en-passant file if the
en-passant capture is illegal (e.g. pinned pawn, or pinned enemy capturing
pawn). Under `gigachess::compat::shakmaty` and the default `gigachess`
semantics those positions omitted the ep key; Polyglot (and gigachess)
include it.

**Detection vector** (the only class of divergent positions):

```text
FEN:    8/8/8/8/k2Pp2Q/8/8/4K3 b - d3 0 1
shakmaty (Legal):  0x9f26fb3044738771
turbochess (Pseudo): 0x83bf25e378cb17d0
```

**Procedure:** re-hash. Do not try to patch stored hashes — the condition is
position-dependent and not recoverable from the stored value. Re-run your
indexer over the games (see §4 for the replay loop; `replay_moves2_hashes`
yields the new hashes incrementally).

Standard-chess positions hash **bit-identically to the Polyglot book
specification** (startpos `0x463b96181691fc9c`, Kiwipete
`0xc3ce103f01d15e1d` — differential-verified against python-chess), so
opening-book interop is unaffected.

## 2. Castling hash keys: per (color, rook file)

- Standard chess: the a/h-file keys **are** the Polyglot castling keys
  (768..771) — hashes of standard positions are unchanged by this switch.
- Chess960: keys for rook files b..g are compile-time constants derived from
  a documented splitmix64 PRNG (`zobrist::CASTLE_KEY_SEED = 0x00C0FFEEDABAD00D`).
  If you stored 960 hashes computed with a side-of-king fold (python-chess /
  JS turbochess style), those were lossy and cannot be mapped — re-hash the
  960 games.

## 3. moves2 castling words: king→final-square → king→rook-square

Old blobs encode standard castling as the king's final square
(`e1g1`/`e1c1`/`e8g8`/`e8c8`). New blobs encode castling as
**king-from → rook-square** (`e1h1`, `d1f1`, …) — the only unambiguous form
for Chess960 (UCI-960 / cozy-chess convention). Decoding is by
*destination-own-rook detection*: a king move whose destination holds the
mover's own rook is castling; no file heuristics are used.

**Position-aware re-encode procedure** (a castling word is only identifiable
once the position before it is known — replay sequentially):

```text
words_in  : little-endian u16 stream of the old blob
words_out : empty
board     : Board::from_fen(start_fen)
for word in words_in:
    (from, to, promo) = decode(word)
    piece = board.piece_at(from)
    if piece.role == KING
       and board.piece_at(to) is a rook of piece.color   # already new format
       and to is one of board.castling_rook_squares():
        emit word unchanged                       # new-format castling
    else if piece.role == KING
       and piece.color king file == e-file (or any) and to == king_final_square
       and is one of e1g1/e1c1/e8g8/e8c8 shapes
       and board.castling_rights() has the matching side
       and board.castling_rook_square(side) != to:
        rook_sq = board.castling_rook_square(matching side)
        emit encode(from, rook_sq, promo)         # RE-ENCODE
    else:
        emit word unchanged
    board.play(decoded move)
```

In practice the old-format detector reduces to: the mover is a king, `to` is
the king's final square (g/c-file) for a right the side still holds, and `to`
does **not** hold the mover's rook. Standard blobs only ever contain the four
shapes `e1g1 e1c1 e8g8 e8c8`.

After re-encoding, verify: replay the new blob and compare the final FEN and
per-ply hashes against a reference implementation.

## 4. shakmaty → gigachess API mapping

| shakmaty (0.30) | gigachess | Notes |
|---|---|---|
| `Chess::default()` / `Chess::from_setup` | `Board::startpos()` / `fen::parse_fen` | FEN parser validates + rejects illegal placements |
| `pos.legal_moves()` | `board.legal_moves()` | `ArrayVec<Move, 256>`, zero-alloc |
| — | `board.pseudo_legal_moves()` | engines with their own legality filters |
| `pos.san_candidates` + `San::disambiguate` | `san::move_to_san(&board, mv)` | byte-identical to `SanPlus` (differential-tested) |
| `San::to_move` | `san::san_to_move(&board, tok)` | |
| `pos.play(m)` | `board.play(m)` / `make_move_unchecked` + `unmake_move` | unchecked pair is the engine hot path |
| `pos.castling_rights()` | `board.castling_rights()` + `castling_rook_square(bit)` | rights carry their rook squares |
| `zobrist::Zobrist64` + `EnPassantMode::Legal` | `board.zobrist()` (incremental) | Pseudo ep; see §1 |
| `zobrist::update_zobrist_hash` | `board.zobrist()` after `make_move_unchecked` | always O(1) (shakmaty bails out in pinned-ep positions) |
| FEN strings as replay carrier | `replay_moves2_batch` / `database::replay_moves2_hashes` | O(n) per game, no string round-trips |
| legal-movegen scan to decode a stored move word | direct `Move::from_word` + `board.play` | O(1) decode; castling via own-rook detection |
| UCI: `e1g1` | castling words are `e1h1`-style; `Board`-aware UCI rendering keeps `e1g1` for standard positions | per-variant convention (ADR-003) |

### Worked example: the masters_pack replay loop

**Before (shakmaty, O(n²) per game):**

```rust
let mut pos = Chess::default();
for san_token in game {
    let mv = San::from_ascii(token)?.to_move(&pos)?;
    pos = pos.play(mv)?;
    // per decoded move: rebuild FEN, re-replay from ply 0 to index positions
    let fen = fen::ToFen::fen(&pos);
    let hash = zobrist_hash::<Zobrist64>(
        Chess::from_setup(Position::from_fen(fen)?)?, EnPassantMode::Legal,
    );
    index(hash);
}
```

**After (gigachess, O(n) per game):**

```rust
use gigachess::database;

// Import: PGN movetext -> binary moves2 (streaming, no intermediate Strings).
let blob: Vec<u8> = database::parse_movetext_to_moves2(&start_fen, movetext)?;

// Index: incremental Polyglot hashes for every ply, in one pass.
let words: Vec<u16> = blob.chunks_exact(2)
    .map(|p| u16::from_le_bytes([p[0], p[1]]))
    .collect();
for (hash, ply) in database::replay_moves2_hashes(&start_fen, &words)? {
    index(hash, ply);
}

// Render: moves2 -> canonical SAN movetext (shakmaty-identical bytes).
let pgn = database::moves2_to_san_movetext(&start_fen, &blob, "1-0")?;
```

The `database::position_stats` builder aggregates per-position move counts
and game samples across whole batches on Rayon's pool with sequential-order
parity.

## 5. Chess960 notes

- FEN: standard `KQkq` letters select the outermost rook on that side of the
  king (X-FEN, python-chess-compatible); Shredder file letters (`HAha`) are
  accepted for any rook file; output follows the X-FEN ambiguity rule.
- Castling legality is path-based: emptiness between king and rook, king-path
  safety in original occupancy at the start, king-vacated occupancy in
  transit, and final relocated occupancy at the destination. King and
  rook final squares g/f + c/d.
- Adjacent king+rook castling swaps the pieces; the moves2 word is still
  king→rook-square and decodes unambiguously.
- Validated against python-chess: 23,907 positions (legal move sets, perft,
  FEN round-trips, standard-chess Polyglot hashes) via
  `scripts/diff_python_chess.py`.

## Slider backend inspection

The old attacks::tables(), Tables and SliderTable exposed a separate
legacy runtime magic search that was not used by the active slider kernels.
They are removed. Use attacks::rook_blocker_mask, bishop_blocker_mask
and uses_hardware_pext for supported inspection without allocating tables.
Use rook_attacks, bishop_attacks and queen_attacks for attack sets.
There is no change to the Board96 or moves2 encoding.
