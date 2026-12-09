## ADDED Requirements

### Requirement: Recognize PGN token boundaries

When the importer skips annotations and encodes moves, the output SHALL equal the canonical unannotated mainline word for word.

#### Scenario: Recognize PGN token boundaries

- **GIVEN** legal mainline SAN contains an adjacent brace comment, a numeric NAG, or uses zero-spelled castling
- **WHEN** the importer skips annotations and encodes moves
- **THEN** the output SHALL equal the canonical unannotated mainline word for word.
