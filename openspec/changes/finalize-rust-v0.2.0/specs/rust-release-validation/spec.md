## ADDED Requirements

### Requirement: Reproducible competitive release selection
The release SHALL select a single maintainable production configuration using repeatable, matched benchmarks against version 0.1.11 and pinned peers, while preserving all correctness and public contracts.

#### Scenario: Cross-platform benchmark selection
- **WHEN** final candidates are compared
- **THEN** the original strict 522-case matrix SHALL run on all six platform/mode environments with paired repeats, raw evidence and provenance.
- **AND** cold and supplemental matched-output results SHALL remain separate from strict win counts.
- **AND** selection SHALL consider material gains, regressions and variance, not require universal superiority or rely on a historical peak.

#### Scenario: Bounded replay research
- **WHEN** the pending rounds and focused replay diagnostics finish
- **THEN** at most one additional batch of up to three targeted variants MAY be evaluated before release stabilization.
- **AND** remaining deficits SHALL be disclosed with evidence and accepted only if consistent with the release gates.

### Requirement: Replay contracts and correctness
Checked packed replay SHALL reject illegal input at the first offending ply; trusted paths SHALL document their input preconditions. Full Board operations SHALL preserve all promised state and caches.

#### Scenario: Comparable replay measurements
- **WHEN** GigaChess and Shakmaty are benchmarked
- **THEN** native checked/trusted replay and equivalent-output final/per-ply replay SHALL be labeled separately.
- **AND** prepared move benchmarks SHALL distinguish whether preparation is timed; compact or deferred state SHALL pay conversion where full state is required.

#### Scenario: Prepared or compact optimization
- **WHEN** a new replay API is adopted
- **THEN** the packed 16-bit storage format SHALL remain unchanged, stale cached state SHALL not escape through a full Board API, and all promised state SHALL match the reference at every promised boundary.

### Requirement: Release integrity
The next Rust release SHALL be version 0.2.0, with validated manifest, lockfiles, correctness, supported-platform tests, documented performance, and package dry run.

#### Scenario: Publication
- **WHEN** maintainer authorization and all release gates are satisfied
- **THEN** the release SHALL be merged, tagged from validated main as v0.2.0 and verified on GitHub and crates.io.
- **AND** existing published tags or versions SHALL NOT be rewritten.

#### Scenario: Documented residual performance gaps
- **WHEN** strict native trusted replay remains slower or snapshot cases lose
- **THEN** the release MAY proceed with documented trade-offs, reproducible measurements and no material unexplained regression versus 0.1.11.
- **AND** documentation SHALL NOT imply universal superiority.
