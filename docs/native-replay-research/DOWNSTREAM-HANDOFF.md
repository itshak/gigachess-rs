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
