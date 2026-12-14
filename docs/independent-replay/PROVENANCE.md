# Independent native replay — source access and decision ledger

Authorized baseline: 76dab009047e4e852b204f230fa4eb25ac49e82c (0.5.1).
Implementation branch: research/independent-native-replay.
Author: independent ChatGPT implementation session, acting on owner assignment.
Source scope: baseline first-party AGENTS.md, Cargo.toml, src/board.rs, src/replay.rs,
src/moves.rs, src/move_event.rs, src/lib.rs, docs/cache-contract.md, existing
first-party replay tests/benchmarks, and CI configuration. No comparator source,
experimental refs/diffs, external research records, restricted Room 1 material
or implementation-specific comparator profiles accessed. The project context
contains high-level project goals, not an implementation of comparator B.
The worktree shares Git object storage; no filesystem-level access barrier is
claimed. Only the exact authorized checkout is read.

## E01 — hash-only checked replay (initial hypothesis)

Origin: baseline replay_moves2_stream_from returns only final hash and move
count; its private local board never escapes. Baseline docs/cache-contract.md
distinguishes hash and checker maintenance; baseline Board::play, private
make_move_hinted, is_pseudo_legal_with_code, king_safe_hypothetical_role and
make_null_move_with are the first-party primitives used.

Independent deduction: an unobserved checker cache need not be maintained if
all legality checks use the actual position. The ordinary path performs the
same pseudo-legal and hypothetical safety tests as baseline play. Exceptional
moves retain the post-transition king attack test. Failure is terminal and the
private board is discarded, so no rollback is needed. Null legality reads fresh
attacks. No public Board is returned with stale caches; the full-state public
Board::play and replay_moves2_trusted stay unchanged.

Hypothesis: removing checker maintenance and unused failure rollback reduces
cost without changing checked replay semantics. Retention requires exact parity,
controlled release measurements, and primitive nonregression; no speedup
claimed before measurement. No dependency, wire format, or license change.

## E01 local evidence and CI repair

Initial code candidate 36a3c6b2a0a55c79a0c518ecac74856c5291c929:
4/4 targeted tests passed, including 131072 exhaustive word/prefix cases,
960 starting arrangements, and exceptional custom positions. Local synthetic
25000-game, 1983380-ply run: six paired A/C rounds, A median 98.291 ms,
C median 78.320 ms, median paired speedup 1.2593. Every per-game output
matched exactly. Raw samples and build identities preserved in evidence/e01-local.
The shared server is not an isolated qualification runner; results preliminary.
One C round was slower than its paired A. A2 and B were absent.
CI 49402005961 hash control failed at manual rustc linking (E0463); replace
probe linkage with Cargo-managed example builds. macOS-14 jobs cancelled
without steps; retry on macOS-15. Narrow baseline fetch to exact authorized
revision. This changes infrastructure only, not E01 implementation or tests.
