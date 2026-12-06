# Proposed 0.4.0 release staging

Supersedes the earlier geometry-only release staging. Product source is
0a4f6a461cea802c2d94444778c90dada3414506, with explicit variant and native
move-event support. The prior 8ff8e36c correctness result and contributor
review are historical evidence, not a substitute for qualification of the
new source. Staging changes version metadata, documentation and a
non-publishing package preflight, with a single non-native dev-only lock
update removing yanked pin-project-lite 0.2.17.

Required gates: exact product six-platform correctness and paired timing;
review of runner anomalies and supplemental independent tests; P0 and
contributor contract review; packaged tests and external consumer;
explicit owner authorization before production merge or release tag.

Board96 v1 and moves2 do not change; exact identity includes the explicit
variant flag independently of position hashes. No production dependency
changes. JS/Swift variant parity is separately staged and qualified.

After approval, reconcile the approved exact implementation and staging
changes, record the real release date, qualify the resulting merge
candidate, merge and tag only with owner authorization. The existing
tag workflow publishes to crates.io. Verify publication and coordinate
a single downstream pin. Never tag this or an evidence-only branch
before approval.
