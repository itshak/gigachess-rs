## ADDED Requirements

### Requirement: Legal en passant identity
The public primitive SHALL return the target only when at least one legal EP move exists.

#### Scenario: Pinned pawn
- **WHEN** every candidate EP capture exposes its king
- **THEN** the primitive SHALL return no target

### Requirement: Square threshold equivalence
Threshold square SEE SHALL equal the exact square score compared with the threshold.

#### Scenario: No admissible capture
- **WHEN** the square has no admissible initial capture
- **THEN** both exact and threshold SEE SHALL return None
