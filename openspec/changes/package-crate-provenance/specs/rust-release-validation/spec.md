## ADDED Requirements

### Requirement: Verify redistribution notices in the archive

When the release qualification unpacks it in a fresh external consumer, both archives SHALL match and include a verified provenance manifest and required notices, with no unpublished experiment targets.

#### Scenario: Verify redistribution notices in the archive

- **GIVEN** a clean candidate package is built twice on the pinned release toolchain
- **WHEN** the release qualification unpacks it in a fresh external consumer
- **THEN** both archives SHALL match and include a verified provenance manifest and required notices, with no unpublished experiment targets.
