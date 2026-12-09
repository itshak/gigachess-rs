## ADDED Requirements

### Requirement: Validate complete words before formatting

When the exporter is called in either Cargo profile, it SHALL report the first invalid ply without emitting a successful shortened game or unwinding.

#### Scenario: Validate complete words before formatting

- **GIVEN** a byte stream ends after one byte or contains a three-rank pawn push
- **WHEN** the exporter is called in either Cargo profile
- **THEN** it SHALL report the first invalid ply without emitting a successful shortened game or unwinding.
