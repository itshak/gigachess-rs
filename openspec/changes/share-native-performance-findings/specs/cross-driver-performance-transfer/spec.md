## ADDED Requirements

### Requirement: Evidence-led native performance transfer
The project SHALL evaluate relevant sibling-driver findings without weakening correctness or native performance.

#### Scenario: A finding is applicable
- **WHEN** pinned independent evidence identifies a reusable optimization
- **THEN** compare the existing implementation with the candidate on equivalent operations
- **AND** adopt only after semantic parity and no credible regression

#### Scenario: Qualification incomplete
- **WHEN** an applicable gate remains unverified
- **THEN** retain work in progress status and leave release acceptance unchanged