## MODIFIED Requirements

### Requirement: Public state and replay SHALL not corrupt unrelated boards
Public board state and checked replay SHALL preserve independent board ownership and reject invalid input without exposing corrupted state.

#### Scenario: Castling ownership
- **WHEN** a consumer makes, unmakes or clones a board, or inspects a second
  board's castling rights
- **THEN** modifications to a different board cannot silently alter its
  castling state or cached hash.

#### Scenario: Trusted versus checked moves2 replay
- **GIVEN** untrusted 16-bit moves2 input
- **WHEN** using the checked-replay API (JS `Board.fromMoves2Checked`, Rust
  `replay_moves2_stream`)
- **THEN** the first illegal move is rejected/reported with its ply, without
  exposing a corrupted board to the caller.
- **AND** a separate explicitly documented trusted fast replay path remains
  available for already validated stored games; native API signatures may evolve under ADR-007/021 with migration.
- **AND** Uint8Array little-endian transport supports odd byte *offsets*;
  the checked parser rejects odd byte *lengths*.

