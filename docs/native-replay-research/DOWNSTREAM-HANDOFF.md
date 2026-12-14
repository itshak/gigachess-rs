# Research handoff for ChessDB Exec and PlyByte agents

This is a research interface checkpoint, not a freeze, package publication
or instruction to merge a driver. Coordinate any actual production API
change with the owner/coordinator.

## Candidate and evidence

Use exact integrated candidate 7de4c1703befeb6c92853ac1ccddc7d6c0912214
with feature replay-research for diagnostic consumer tests only.
Original fused candidate 536bdddb47558e2ac2fee56ab274b8113853276c
qualified at 25K/100K/million-source. Minimal full-event kernel qualified
at 25K (45.8% paired lower latency than separate event baseline),
not yet at 100K/million. See SCREEN-MILLION-MINIMAL.md. Independent
reachability branch 1a65d47740e5eb60fa82d1606f62a0edfc7921c1
remains independently tested, not merged.

## Required downstream design

ChessDB Exec owns selection of predicate demands, branch traversal,
persistent query state, cancellation and early exits. The library
should not duplicate those policies. Fast callback gets post-move board,
complete MoveEvent and one-based ply, no ply-zero callback. Consumers
that require a pre-move fact must compute it from the initial/predecessor
board or a proven event field; do not substitute a post-board fact.
Hash/checkers are deliberately stale; forbid fast lane for consumers
needing them, or select a fully coherent lane. Refresh before passing
to full-state consumers; verify all downstream semantics. The callback
can stop at every ply. Keep branch-specific board start and exact
variation identity. No automatic claim that a mainline certificate
covers a branch, edited game, new record, or another starting position.

PlyByte owns durable storage admission, snapshot verification and
borrowed native access. The diagnostic accessor is temporary and not
in production. A scoped immutable range and exact copied start remain
valid only within that borrow; record/snapshot identity and cancellation
are separate. Pointer equality of nonempty live ranges in one pinned
snapshot is a diagnostic check, not a persistent trust proof; zero
length ranges cannot distinguish records. The certificate itself
contains no storage identity and does not establish authenticity of
an external file. Do not allow a caller-provided trust boolean to
authorize untrusted replay. Keep checked fallback for uncertified,
mutated, imported, corrupt or ambiguous data. Never reuse certification
across unrelated snapshots using an address or hash alone.

## Consumer experiments requested (not production changes)

Use exact reference and candidate, same query results including
ordered matches, earliest/latest/persistence semantics, branches
and all errors/cancellations. Measure cold validation+replay, warm
admitted replay, actual number of moves inspected and returned, early
exit, full/no-event/partial-demand query workload separately.
Include position, material, piece/capture, mirrored/OR/exclude,
opening explorer and variations where supported; compare both
runtime and memory. Track snapshot pin duration and preparation
memory explicitly. A per-game Board copy per certificate is not
acceptable as a free or negligible cost on large corpora. A
proof-bearing storage contract that amortizes admission must be
reviewed independently; no format expansion assumed. Include
the actual published GigaChess 0.5.1 reference in downstream paired
tests, not only the internal separate-event reference.

No production change is requested until qualified and authorized.

## Native access follow-up

See [SCREEN-INTEGRATED-NATIVE.md](SCREEN-INTEGRATED-NATIVE.md): integrated minimal native scan 17.9% behind SCID on 25K, prepared view diagnostic 7.6% faster but not equivalent. The pinned PlyByte point lookup performs two database gets; its existing opening cursor pattern is the basis for a temporary CI-only sequential scan experiment 49251367438. PlyByte agent should independently investigate ordered native cursor and sparse survivor access without assuming dense-scan findings apply to all queries. No production modifications have been made.


## Current qualified warm native checkpoint (2026-12-14)

Supersede earlier diagnostic pin for warm replay with isolated
2e19b9816aa1472db2dac6d5247176e6a34e24c7. See
[SCREEN-NATIVE-PARITY.md](SCREEN-NATIVE-PARITY.md). New native
cursor run 49251367438 shows 18.2%/16.8% paired cursor improvement
and SCID-relative ratios 0.95336/1.00406 on 25K/100K.
Actual token layout 24 B vs 128 B, not 112 B. This independently
corroborates PlyByte A05 point-get versus cursor measurements.
PlyByte agent's research/compact-adaptive-native-indexes
bcf693a7738a2fe59d8e330b1c3ba88bcb053694 already records the
access-only screen; use the exact new temporary patch and evidence
to justify production-design qualification, not an unreviewed merge.
ChessDB dossier 447c6a9fcaac3ea6e1ddd22c6c3027458b101011 explicitly
identifies the post-event epoch consumer as outstanding. Preserve
its compiled target, outgoing continuation, branch-local semantics
and native planner freedom. Coordinate a diagnostic event-driven
adapter using the isolated candidate, actual ordered query results,
observed plies, and both preparation and scan costs.
Do not require every native driver to use the same lane.

Fast admission tests are now passed for the two research revisions;
not yet a production authorization. New checked prefix source
2832fde9b2ee1fbe79014e60dda9765c57d36660 is a separate unqualified
experiment: on early Break the unread suffix is not validated;
never use it where whole-record validation is required without
separate proof. Preserve cancellation/error order and staged outputs.
No production repository modifications or publications.


## Checked-prefix qualification update

Source 2832fde9b2ee1fbe79014e60dda9765c57d36660 passed the
25K checked-prefix smoke job 49314873854 (both Magic and PEXT),
23.0–29.2% paired lower latency vs separate checked event+play_fast.
Matched output and observed plies on the valid corpus. Cold full
admission plus replay was slower for every tested one-off workload,
particularly early prefixes. Use the checked lane only where
unvalidated suffix semantics are acceptable; no change to driver
error/cancellation policy. See [SCREEN-CHECKED-PREFIX.md](SCREEN-CHECKED-PREFIX.md).
Observed active ChessDB checked/post-event consumer branches; no
duplicate downstream implementation. Existing public primitive
regression gate flagged six sub-1.6% slowdowns in isolated
feature-enabled candidate despite exact correctness witness.
Keep production HOLD pending attribution and strict gate resolution.


## Million and checked prefix qualification update

Isolated 2e19b9816aa1472db2dac6d5247176e6a34e24c7 now passed
million-source full-event (39.1% paired reduction) and UCI (37.7%),
with exact 66,636,922-ply intermediate parity and independent
UCI oracle. Admission still costs ~5.9 seconds separately.
Checked prefix 2832fde9b2ee1fbe79014e60dda9765c57d36660 passed
100K, 25.6–29.7% paired reductions; scope remains checked prefix,
not whole-record admission. Experimental role planes
95598d18e62021b79d0e61716257e401dd393e68 passed 25K; complete event
20.7% further reduction, positions 31.2% vs existing fast transition.
100K and native SCID promotion pending. Do not replace upstream
pin automatically: coordinate actual query results and validation
requirements with ChessDB and PlyByte. See [SCREEN-MILLION-AND-LAYOUT.md](SCREEN-MILLION-AND-LAYOUT.md).
Research disabled code text matches published across six tested
binaries/backend combinations, but enabled feature changes layout
and strict primitive gate remains HOLD. No production release.


## Scope-specific role decoder and validation-tail update

Native 25K matched scan using 95598d18e62021b79d0e61716257e401dd393e68
with temporary sequential visitor: paired 19.3% lower latency than
SCID (run 49318755421 smoke); 100K pending. Certified role planes
accepted for promotion only. Checked role-plane branch 9489372a
passed semantics but regressed all four modes (+2.9–7.6%), REJECT
for performance adoption; retain checked chain 2832fde9.
New optional full-record observer 1e7ecd82eb6616a7125fadcefab69d100fcd1785
stops predicate observation but validates suffix and polls cancellation
until terminal. Fallible callbacks; provisional results until success.
Qualification 49320230333 pending. Do not confuse with prefix-only
lane or assume it satisfies driver's existing error/cancel ordering.
Exact feature-only control demonstrated reproducible PEXT FEN
regression despite unchanged Rust source. Featureless isolation
experiment 4d977b58 is NOT an authorized public API or release.
See [SCREEN-NATIVE-PLANES-AND-FEATURE-CONTROL.md](SCREEN-NATIVE-PLANES-AND-FEATURE-CONTROL.md).


## 100K role planes and consolidated research revision

95598d18 native role planes confirmed at 100K: 22.8% lower warm
native latency than official SCID, 16.2% lower than same-run chain
cursor, exact output parity. Demand-specific 100K confirms 20.7%
additional full-event improvement and 31.5% position-only reduction
vs existing fast transition. Full-record observer 1e7ecd82 passed
25K, 16.7–28.5% latency reduction with every record fully checked.
No-op timed cancellation poll; actual driver cancellation/order
and staging must be preserved and independently qualified.
Consolidation 471b176b758e68e63864be7d520d960a479e86ea combines
certified planes with checked chain, optional full-record observer.
Do not replace consumer pins automatically: exact combined
qualification is pending. Featureless strict gate failed; retain
feature-gated research contract. No macOS acceptance after retry
cancelled before execution. See [SCREEN-NATIVE-100K-CONSOLIDATION.md](SCREEN-NATIVE-100K-CONSOLIDATION.md)
for exact evidence and new million native run.


## Consolidated strict-gate checkpoint

Exact 471b176b758e68e63864be7d520d960a479e86ea passed both
research-disabled primitive gates (all six executable text sections
match published), Linux x86/ARM contract and Rust 1.88 consumer.
Both research-enabled gates failed (Magic up to 2.71%, PEXT up to
1.80% adverse); no production acceptance. See
[SCREEN-CONSOLIDATED-GATE-CHECKPOINT.md](SCREEN-CONSOLIDATED-GATE-CHECKPOINT.md)
for all twelve cells, controls and assembly comparison.
Native million projection/reimport passed, official SCID comparison
pending. Independent all-960-start multi-ply variant and atomic
cancellation correctness run 49326332828 pending. Retain exact
research pin; do not conflate default gate pass with enabled
research API acceptance. No publication.

## Issue #48 convergence

Use [ISSUE-48-CONVERGENCE.md](ISSUE-48-CONVERGENCE.md) for current exact
pin, evidence, admission provenance, fallback, error and cancellation
contract. Consolidated 100K and million demand runs passed; enabled
primitive gate remains HOLD. Agent 2's 49360173610 may use 471b176b
only as diagnostic; new aebabc84 cancellable admission is a separate
proposal and not a replacement pin. Exact native million retry
49361419806 and hosted macOS ARM 49361634881 outstanding.


## Final bounded engineering checkpoint

Read [ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md](ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md)
for the latest authoritative statuses. Native million run 49364172431
SUCCESS: 996,160 games, 66,636,922 plies, exact digest a41ba9da8fa643a1,
paired B/SCID .936317 [.935270,.938119], 6.37% lower latency.
Cancellable admission and macOS ARM completed. All bounded retries
closed. Strict enabled gate remains HOLD; no waiver. Preserve
released 0.5.1 for current production, research pin 471b176b,
separate optional 2b250ba6. No independent acceptance or publication.
