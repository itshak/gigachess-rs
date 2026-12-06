# GigaChess 0.4.1 publication gate

The independent primitive checks and public CI are qualification only. No
tag push publishes. P0 and owner must explicitly approve the exact source.
Integrate the accepted candidate into main, rerun the complete
prepublication-primitives workflow on that exact main commit, review timing
and confirm all six jobs and package job passed. Set the actual changelog
release date before final qualification (or document it in the release).
Only then create the matching v0.4.1 tag at that commit.

GitHub environment crates-io-release is configured and independently verified with
required owner reviewer, no admin bypass, and main-only deployment policy.
Self-review is enabled for the sole owner; approval remains a separate explicit action. The owner dispatches Release from main with version, full SHA, and
qualification run ID, and separately approves the protected environment.
Register crates.io Trusted Publishing for owner itshak, repository
gigachess-rs, workflow release.yml, environment crates-io-release; the
workflow intentionally has no long-lived token fallback. The official
rust-lang/crates-io-auth-action (pinned v1.0.6 commit) obtains the OIDC token. No tokens in logs.

The gate downloads the exact qualification artifact, verifies provenance,
package digest, tag, manifest and full source SHA. Publish regenerates the
package on the same toolchain and requires byte equality before requesting
a registry credential. After publication the registry index digest and
downloaded archive must match the verified archive. Only then create a
GitHub release with the verified crate and checksum. If publication already
occurred but later verification failed, do not republish or move tags:
verify index and downloaded bytes independently and reconcile the release.
No release workflow was dispatched by this qualification.

Rayon/position aggregation: see the OpenSpec design. The architecture
change belongs to coordinated 0.5.0, not this additive patch.
