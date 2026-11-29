# rust-release-validation Specification

## Purpose

Require reproducible cross-platform benchmarks, correctness and packaging gates, and transparent public performance evidence for Rust releases.

## Requirements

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

### Requirement: Marketing-oriented and transparent public benchmark presentation
The release SHALL update the GitHub repository README and About description with compelling, evidence-based positioning. Headlines MAY emphasize strengths without listing losses, but detailed public documentation SHALL disclose the complete comparative results and material caveats.

#### Scenario: Public headline and repository description
- **WHEN** the final production release benchmarks are available
- **THEN** the README headline and GitHub About description SHALL foreground validated strengths and compelling speedups using scoped language such as "one of the fastest Rust chess libraries" or "benchmark-leading".
- **AND** any win percentage SHALL use the actual final measured numerator and denominator and clearly defined competitor/scenario scope; historical peaks SHALL NOT be represented as reproducible release results.
- **AND** the actual repository About description SHALL be updated and verified, not merely proposed in the README.

#### Scenario: Complete comparative tables
- **WHEN** a reader examines the README performance section
- **THEN** it SHALL include every benchmark workload category, all eligible tested competitors, actual results and clear wins, ties and losses, including slower GigaChess workloads and competitor leaders.
- **AND** unsupported, missing or non-equivalent comparisons SHALL be labeled, not scored as wins.
- **AND** the README SHALL prominently link a versioned report containing every strict scenario and repeated raw evidence, including all non-wins, and SHALL include platform summaries and improvement versus 0.1.11.

#### Scenario: Caveats and reproducibility
- **WHEN** benchmark comparisons or graphics are published
- **THEN** the README SHALL identify benchmark versions, hardware/platform, compiler/features, corpus, measurement method, variation and practical tie policy.
- **AND** cold-start and matched-output/diagnostic results SHALL remain separate from native strict scores; prepared input, cache and conversion contracts and remaining material deficits SHALL be explained alongside relevant results.
- **AND** all numeric claims SHALL be audited against final release artifacts; readable Markdown tables and text SHALL accompany graphics.
