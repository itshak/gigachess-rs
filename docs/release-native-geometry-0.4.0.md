# Proposed 0.4.0 release staging

No publication or production merge is authorized by this branch. The exact Rust implementation is 8ff8e36cc9e3995f1bc9e9428cf3b0a98b28321c. This branch changes version metadata, documentation and a non-publishing package validation workflow only.

Required gates:
- initial public six-platform correctness and paired results;
- revised candidate full six-platform result, including threshold checksum agreement;
- focused timing review of macOS / Windows ARM anomalies, preserving all raw results;
- review of exact geometry and exchange contracts by P0 and the CBVault maintainer;
- package preflight, packaged tests and external consumer;
- explicit owner approval before any merge or tag.

Release procedure after approval: reconcile the reviewed implementation and release staging changes, record the actual release date in CHANGELOG, confirm exact resulting commit CI, merge to main, tag v0.4.0 only when publication is authorized (the existing tag workflow publishes), verify registry and GitHub release, and then coordinate a single downstream dependency pin. JS and Swift API changes are separate; no wire format bump. Never release based on an evidence-only branch or an unqualified experimental revision.
