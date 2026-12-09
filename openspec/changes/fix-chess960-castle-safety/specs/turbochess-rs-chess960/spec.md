## ADDED Requirements

### Requirement: Verify the king before the rook moves

When a caller asks about b1a1 or submits it to a checked replay lane, all checked paths SHALL reject the castle atomically, and the generated set SHALL omit it.

#### Scenario: Verify the king before the rook moves

- **GIVEN** a Chess960 king starts on b1 with its rook on a1 and an attacking rook on h1
- **WHEN** a caller asks about b1a1 or submits it to a checked replay lane
- **THEN** all checked paths SHALL reject the castle atomically, and the generated set SHALL omit it.
