## ADDED Requirements
### Requirement: Explicit geometric and legal semantics
The core SHALL expose geometric attack queries independently of actual capture legality. Geometric attacks include pinned pieces and friendly occupied endpoints. Legal capture origins SHALL be scoped to the current turn, exclude friendly pieces and kings, and account for en passant and king safety.
#### Scenario: Pinned attacker
- **WHEN** a pinned knight geometrically attacks an opposing pawn
- **THEN** geometric attackers SHALL include it and legal capture origins SHALL exclude it.
### Requirement: Reusable line geometry
The core SHALL expose existing between and line masks, absolute pin masks, blocker-removal x-rays, single-blocker relations and newly uncovered attackers. Tactical classification is outside the core.
#### Scenario: Discovered line
- **WHEN** one blocker is removed from an occupied slider ray
- **THEN** newly visible squares and newly revealed slider origins SHALL be queryable.
### Requirement: Local material exchange
SEE SHALL score a forced initial capture and optional optimal recaptures on the same destination. Legal mode SHALL enforce king safety and geometric mode SHALL ignore non-king pins but prohibit unsafe king captures. Promotion values SHALL be configurable through material values; initial en passant SHALL remove the captured pawn. Quiet, malformed, null and castling moves SHALL return no score. The threshold API SHALL agree with comparing the exact score against the same threshold, including inadmissible captures.
#### Scenario: En passant exposes king
- **WHEN** en passant opens a line to the moving side's king
- **THEN** legal SEE SHALL reject the move, while geometric SEE MAY evaluate it.
### Requirement: No representation change
Board96 and moves2 SHALL retain their existing binary contracts. Unused primitives SHALL introduce no mandatory board state or hot-path work.
#### Scenario: Existing clients
- **WHEN** clients do not invoke new queries
- **THEN** existing move generation, replay and perft semantics SHALL remain unchanged.
