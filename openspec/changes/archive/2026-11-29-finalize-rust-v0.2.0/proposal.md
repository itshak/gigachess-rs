# Finalize GigaChess Rust 0.2.0

## Why

The current main manifest is 0.1.11. Extensive competitive research has produced a historical 497/522 strict-case peak, but repeated results vary and trusted native replay remains a meaningful gap. Finish the work with a bounded release stabilization phase rather than indefinitely optimizing benchmark win counts. The next release is 0.2.0, not a patch release.

## What Changes

- Consolidate the three prior Rust changes into this single spec-driven change. Their complete original records are preserved under docs/research/superseded-openspec/; completed tasks are historical evidence, not a claim that all release gates are satisfied.
- Recover rounds 42–43 and focused replay CI; evaluate the champion, quiet/displacement candidates, prepared, compact, batch and cache-isolation lanes under explicit contracts. Conduct at most one additional targeted experiment batch if a reproducible replay deficit justifies it.
- Select one maintainable production configuration, retire experimental feature plumbing from the shipping API, and validate correctness, downstream compatibility and performance.
- Preserve checked and trusted packed replay, shared JS/Rust rules and wire format. Consider a separate prepared or final-state API only if safe, useful and demonstrated; do not silently weaken a full-state API.
- Rewrite the GitHub README and repository About description as a prominent, marketing-oriented presentation of the validated 0.2.0 performance leadership and gains over 0.1.11. Publish complete, transparent benchmark comparisons including losses, ties, unsupported cases, variability and contract caveats; emphasize strengths in the headline without implying universal superiority.
- Prepare documentation, benchmark evidence, version 0.2.0, release packaging, and final GitHub/crates.io release after gates pass and maintainer approves release execution.

## Capabilities

### New Capabilities
- `rust-release-validation`: reproducible benchmark selection, replay contracts, release acceptance and publication integrity.
- `mirrored-core-contract`: preserved shared normative delta from dual-engine hardening.
- `perft-workspace-integrity`: preserved correctness and benchmark fairness requirements, updated for authorized GitHub CI.

### Modified Capabilities
None; existing normative specifications remain in force.

## Impact

Rust crate, Cargo manifests and lockfiles, competitive harness, CI, docs, OpenSpec, GitHub release and crates.io. JS implementation/version is out of scope; shared fixtures and compatibility remain in scope. No release or production code change is performed by authoring this proposal.
