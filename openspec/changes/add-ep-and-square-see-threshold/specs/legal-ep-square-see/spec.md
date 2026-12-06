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

### Requirement: Explicit publication gate
Publication SHALL require a manually dispatched exact version and source commit, successful six-platform qualification of that commit, a verified package and protected release-environment approval. A tag push alone SHALL NOT publish.
#### Scenario: Qualified package
- **WHEN** publication is explicitly authorized and the tag and qualification match
- **THEN** the publish job SHALL compare the archive against the verified package and verify the published archive and index checksum.
#### Scenario: Missing approval or mismatched source
- **WHEN** authorization or qualification is absent or mismatched
- **THEN** publication SHALL NOT proceed.
