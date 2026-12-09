## ADDED Requirements

### Requirement: Enforce playable metadata on FEN import

When a playable board is requested through either FEN entry or native fields, the constructor SHALL return a structured failure before publishing usable game state.

#### Scenario: Enforce playable metadata on FEN import

- **GIVEN** a syntactically valid FEN names f6 as EP with no black pawn on f5
- **WHEN** a playable board is requested through either FEN entry or native fields
- **THEN** the constructor SHALL return a structured failure before publishing usable game state.
