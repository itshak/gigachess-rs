## ADDED Requirements

### Requirement: Parse a common batch start once

When workers compute statistics in any execution order, position counts and earliest game and ply witnesses SHALL match the existing implementation exactly.

#### Scenario: Parse a common batch start once

- **GIVEN** a batch shares a start and contains empty games and illegal suffixes
- **WHEN** workers compute statistics in any execution order
- **THEN** position counts and earliest game and ply witnesses SHALL match the existing implementation exactly.
