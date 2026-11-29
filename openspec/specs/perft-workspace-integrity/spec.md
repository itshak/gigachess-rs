# perft-workspace-integrity Specification

## Purpose

Preserve exact public board state and caller-owned analysis contexts while optimizing recursive perft and move-generation workspace reuse.

## Requirements

### Requirement: Isolated context ownership
Movegen analysis SHALL NOT mutate or overwrite castling plans of another live analysis context.

#### Scenario: Nested Chess960 calculations
- **WHEN** two live analyses calculate moves or perft for separate Chess960 boards
- **THEN** their castling plans and board state SHALL remain independent.

### Requirement: Exact position preservation
Optimized recursive perft SHALL retain legal move sets, piece placement, turn, castling, EP, FEN, clocks, Zobrist/Polyglot and moves2 data. Public move execution SHALL maintain hashes even when perft skips them.

#### Scenario: Reusable workspace
- **WHEN** a perft workspace is reused or a recursive calculation ends
- **THEN** reference node counts and original board state SHALL match exactly.

### Requirement: Fair reproducibility
Each benchmark SHALL compare reference-matching node counts before timing and use equivalent board inputs and compiler optimization.

#### Scenario: Native Rust release benchmarks
- **WHEN** Rust perft performance is measured
- **THEN** paired release builds SHALL use the same optimization level and GitHub CI SHALL cover the authorized native and portable environments.

#### Scenario: Shared JS comparison
- **WHEN** JavaScript hash-skipping is compared as historical or cross-engine evidence
- **THEN** both compared implementations SHALL use equivalent Zobrist initialization conditions.
