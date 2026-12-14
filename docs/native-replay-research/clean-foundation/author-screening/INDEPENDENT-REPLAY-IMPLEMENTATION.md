# Independent GigaChess replay implementation

## Mission

Implement the fastest independently designed native replay facilities possible
on the approved GigaChess foundation C. Match or outperform the existing
numerical reference B on equivalent work. Improving C alone is insufficient.

**Primary optimization objective: combined (fused) forward move execution
and exact move-event generation.** Investigate whether a single logical
transition can produce both the resulting position and requested move facts
while avoiding redundant work. Independently choose the architecture,
algorithm, state handling, implementation and API extensions, using only
the admitted foundation and logical requirements below. Optimize checked
and certified replay and position-only observation as equally important
consumer-facing execution paths. Do not substitute unrelated research for
this assignment. No particular internal algorithm is prescribed.

## Authorized input and working rules

Foundation C source identity: 090da6ee8996f46b2850964a47636c47ce636fac.
Tree: 9fdd0e650f0f3a7f236fee15d9f301f8544ade95.
The history-free source package SHA-256 is
6be713e839d56ec90b8dd7d4e7bfefcec5f5466ab8634877462723943d572cd7.
Begin only from the package actually delivered and approved by the
coordinator. Verify its hash before extraction. Use a new isolated
workspace on aiserver, under the authorized operating identity, with
separate source custody and no other research repository access.
The coordinator supplies the exact isolated location and access scope.
Do not fetch upstream histories, follow repository links in the package,
inspect other agents' source or benchmark machinery, or consult
implementation-specific comparator artifacts. Numerical reference B is a
black box; its source, revision history, design and profiling are not
required inputs. Record your source-access history, original design
decisions, external dependencies and attribution contemporaneously.
Use independent chess-rule references and separately generated logical
fixtures as authorized by the coordinator. Do not request access to the
reference implementation. If accidental exposure occurs, stop the
affected work and report it. If prior work predates the package, declare
its complete access history before the coordinator authorizes reuse.

Use GitHub Actions through the separate authorized workflow/operator
for substantial tests and measurement. Do not publish or merge.

## Functional operation contract

Preserve Board96's exact 96-byte representation, canonical 16-bit moves2,
all existing public contracts, the admitted features, Rust 1.88 minimum
consumer support, dependency and license obligations. Prefer additive
minimal API extensions, not arbitrary renaming or format changes.
The feature-gated module replay::foundation contains the reference
operations and independently admitted primitives available in C.
Preserve reference paths for reproducible correctness testing. Supply
an explicit entry point mapping to the operator for the following
operation families. The operator may adapt names without exposing B.
New optimized methods need not use any particular internal architecture.

| Operation | Inputs | Required observable output and scope |
|---|---|---|
| Combined move execution and facts | Coherent pre-move board, canonical move, checked or already validated authority as appropriate | Exact post-move board and MoveEvent, matching separate reference operations. For untrusted input validate before reporting success. Failure cannot expose partially mutated external state. |
| Word admission | Immutable &[u16], coherent start, null policy | Checked exact binding, first invalid ply or forbidden null; no certificate until full validation succeeds. |
| Byte admission | Immutable LE &[u8], coherent start, null policy | Same logical semantics; odd byte length rejected; no alignment assumption. |
| Shared start | Checked immutable start, exact borrowed record and null policy | Reusable proof of start coherence, then full record admission. No durable proof of record/snapshot identity. |
| Certified word and byte move facts | Valid certificate for exact start and immutable record, callback | Post-move board, exact MoveEvent, one-based ply; Break returns board at that ply. No initial move event. |
| Certified position observation | Valid certificate, position callback | Initial position at ply zero, then each reached position; Break stops immediately including at ply zero. No unnecessary output obligations. |
| Full-cache replay | Valid certificate, position callback | Initial and reached positions, coherent Polyglot hash and cached checkers at every callback, exact terminal or stopped Board96. |
| Checked prefix | Coherent start, exact bytes, null policy, post-event observer | Validated reached prefix only; first error or callback stop; successful stop does not certify suffix. |
| Complete-record checked observation | Same plus fallible observer and poll | Stop observation independently of validation; validate whole suffix, terminal board on success, exact observed/validated counts, distinct input vs consumer errors. |
| Cancellation | Fallible poll and callback | Poll before each word and once after record, including empty record; invalid framing/start reported first. Poll error or observer error aborts; no success or partial certificate. |

A checked record must reject forbidden null, illegal geometry, king capture,
king-safety violations, malformed words, invalid promotion, malformed
framing and incoherent start. Preserve existing null legality (passes
only if allowed and legal); use the exact existing error indices
(zero-based invalid word, one-based event callback). Empty record and
early termination must retain their existing semantics.

MoveEvent contains original canonical word and moving side; action is
Null or Piece with pre-move mover identity, origin, actual destination,
resulting role, optional captured piece identity and original square,
and optional actual castling rook relocation. Preserve promotion and
promotion capture, en passant off-destination capture, castling encoded
king-to-rook word and actual king/rook destinations (including stationary
and swapping pieces in Chess960). Capture of a king is invalid.
Board state must preserve logical piece/color occupancy, side to move,
castling rights and active rook identities, EP, clocks and variant.
No alteration of canonical encoding or representation is permitted.

Fast position/event observation may leave hash/checker caches stale
as in the foundation reference contract; refresh before requiring
coherent full state. Do not silently expose stale caches under a
full-state contract. Caller-provided starting boards and certificate
tokens must retain their required coherence and immutability.
Certificates bind live record and start borrows, not durable
authentication. Drivers remain responsible for source identity,
snapshot/generation, exact variation path, null policy and required
native physical validation. No unchecked constructor, unproven
cross-snapshot reuse or skipped corruption checking.
Callbacks before complete checked success are provisional: preserve
existing staging requirements. Do not change observer ordering,
stop/cancellation precedence or semantics for performance.

## Qualification requirements

Independently reproduce the existing foundation tests. Compare every
new event/position to the admitted separate reference operations on
the same logical input; refresh caches and compare exact Board96.
Full-cache callbacks must compare hash and checkers as well.
Test ordinary quiet moves and captures, promotions, EP, all 960
starting arrangements, castling actual endpoints, nulls, custom
starts, clock saturation and king safety. Include empty streams,
every possible word in representative positions, odd framing, stale
start, invalid/forbidden null, stopped and corrupted suffixes,
callback errors, real cancellation at every boundary including
terminal and empty, and actual typed borrow/lifetime boundaries.
Include divergent and repeated starting positions, short/long games,
rich/pathological fixtures, 25K, 100K and million-game corpora.

Use equivalent timed sinks, not a weaker projection. Separate:
word/byte admission, byte-to-word preparation, shared-start
preparation, warm replay, full-cache replay, position/event early
termination, checked prefix, full checked observation (all callbacks
and stopped observation with fully validated suffix), actual
cancellation, and total preparation-plus-execution. Do not compare
native decoding or database traversal against a prepared replay
without separately accounting for them. Include memory and throughput.
Report meaningful actual downstream operations where available;
do not claim an integrated consumer gain from a replay microbenchmark.

Use x86-64 and ARM64, relevant Magic/PEXT configurations, default
and feature-enabled legacy regression matrix. Preserve old public
behavior. The existing strict primitive rule must not be relaxed.
Preserve original raw failures and results; no favorable-sample selection.

## Performance objective and iteration

See the companion INDEPENDENT-REPLAY-PERFORMANCE-TARGETS.md supplied
through the screened handoff. B is the performance reference; C is
your development baseline. For each meaningful operation target B
or faster, with aspirational 5%, 10%, 20% lower latency than B.
Prioritize combined transition and move-fact replay, positions,
checked prefix and complete-record semantics, and consumer total
cost. Do not waste effort on noise-dominated differences or regress
admission and existing primitives merely to improve replay.

Submit immutable D revisions and source package manifests to the
coordinator. Include source origin, test receipts, design decisions,
API mapping, and rejected alternatives. The independent benchmark
operator builds D and compares equivalent workloads with A/A2/B/C.
The operator returns numerical gap/confidence intervals and
logical correctness failures only. Independently investigate each
material gap; iterate while preserving source independence.
Do not inspect B's implementation, profiling or architecture.
No integration, merge, publication or qualification waiver is authorized.
