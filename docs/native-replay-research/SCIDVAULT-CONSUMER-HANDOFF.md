# Agent 4 dependency and public-interface handoff

Requested by ScidVault Agent 4 in GigaChess issue #48 (comment
7711115043). This is a sanitized interface/provenance declaration by
the implementing agent, not an independent clean-room acceptance.
It contains no external comparator implementation, disassembly,
restricted artifacts, native SCID encoding details or Room 1 material.

## Exact identity and admissibility

- Published control: gigachess 0.5.1, source
  76dab009047e4e852b204f230fa4eb25ac49e82c, registry checksum
  22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c.
- Frozen experimental library:
  471b176b758e68e63864be7d520d960a479e86ea.
  This is NOT the workflow commit b2e5f916 or dossier commit d9b041c.
  Package name/version remain gigachess 0.5.1, MIT, Rust 1.88.
  Source diff against published baseline is additive: 255 lines in
  src/board.rs, 617 in src/replay.rs, two manifest lines, 215 example
  lines and 658 test lines. Cargo.lock unchanged. No new normal
  dependency or change to existing Board96/moves2/public API.
  Feature replay-research=[] exposes the research module.
- Separate optional cancellable-admission proposal:
  2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd, not included in the
  frozen library pin. Do not combine them or assume one pin proves
  the other.

Implementer provenance declaration: the additions were authored as
GigaChess-local Rust changes using its existing chess-rule and board
interfaces, public logical requirements, and independently generated
chess fixtures. No official SCID source text was copied into these
library changes, and no ScidVault restricted Room 1 material was used.
The source ancestry is directly rooted in the published GigaChess
revision. No new external code dependency is introduced.

**Material limitation:** this research program included examination of
public official SCID implementation architecture for a performance
comparison. The implementing agent is therefore not a comparator-blind
Room 2 author. No copied comparator implementation is known in the
candidate, but an implementer declaration and a source diff are not
independent proof of absence of implementation-derived influence.
The exact source must be reviewed against ScidVault's established
clean-room rules by its authorized provenance reviewer before even
isolated research dependency integration. This document does not
certify Room 2 admissibility. Retain released 0.5.1 if clearance is
not granted. Do not give the Room 2 agent comparator source, comparator
implementation analyses, assembly, or unsanitized research artifacts.
No review of restricted Room 1 or comparator material is requested
of the Room 2 agent.

## Dependency isolation, only after provenance clearance

Keep existing registry 0.5.1 as A/A2. A dependency-only control may
select the exact git revision above via a disposable workspace-level
Cargo patch for crates.io gigachess. Keep all other dependencies,
feature selections, driver code, profile, and workload identical.
Ensure cargo metadata and cargo tree show one intended GigaChess
source (no registry/git duplicate); capture exact Cargo.lock diff
and executable identity. For a research API invocation arm explicitly
enable gigachess/replay-research in the consumer's dependency feature
selection and measure it separately from dependency-only/adapter-only
controls. Do not change Cargo.toml, Cargo.lock, published pins or
production branches in this handoff. Do not treat equal package
version strings as equal source identities.

## Public interface behavior (experimental, not stable API)

Module gigachess::replay::research, at the frozen 471b176b revision.
Input bytes are canonical GigaChess moves2 little-endian u16 words,
not raw SI3/SI4/SI5 bytes. Native record framing, decode,
annotations/variations, native source validity and record boundaries
remain ScidVault responsibilities. Do not use this module to accept
malformed native data or bypass existing native physical validation.

- replay_checked_prefix(start, bytes, allow_null, callback) returns
  Result<(Board, usize), CertificationError>. Start coherence and even
  framing checked first; legal post-move events at one-based plies.
  Flow::Break stops both observation and validation. Suffix is not
  validated. Only use where the existing driver contract permits
  that exact prefix scope. Callback cannot return a typed consumer
  error; do not silently weaken cancellation/error precedence.
- replay_checked_observe_full::<MINIMAL_TAIL, E, F, P> takes coherent
  start, exact bytes, allow_null, fallible observer and fallible poll.
  Observer Result<Flow,E>; poll Result<(),E>. Break stops observations
  only; every remaining word is checked. Poll before each move and
  once at completion, including an empty record. Framing/start errors
  precede polling. Result<CheckedObservation,CheckedObservationError<E>>
  distinguishes input errors from consumer errors. Terminal board
  and observed/validated ply counts returned on success. Outputs from
  earlier callbacks are provisional until successful completion.
  Both tail options are research controls, not a universal policy.
- ValidatedReplayStart::new(&Board) checks coherence once and holds
  immutable start. certify_fast(&bytes, allow_null) fully checks
  even framing, all words and null policy, returning
  SharedStartCertifiedBytes with immutable start and exact live range.
  No certificate on error. The alternative SharedStartCertifiedBytes
  constructors also require checked admission. No unchecked public
  constructor. No per-word cancellation hook in frozen certify_fast;
  do not use it when it would weaken existing cancellation guarantees.
  The separate optional proposal is not authorized for integration.
- Certified replay_fast_events_minimal / replay_fast_events_planes
  callbacks receive post-move Board, complete MoveEvent and one-based
  ply. replay_positions_reference / replay_positions_minimal include
  the initial endpoint at ply zero. Break stops replay. No new
  validation implied by these replay callbacks: legal admission was
  completed first. No event construction needed for a position-only
  consumer contract. Select only the actually required output.
- MoveEvent preserves canonical word, actual piece endpoints, actual
  captured square and castling rook relocation. Null is an explicit
  action. Do not interpret encoded castle destination as actual king
  destination. Keep custom starts, Chess960 identity and null policy.
- CertificationError invalid/null move index is zero-based; event
  callback ply is one-based. Fast-mutated boards have stale hash and
  checker caches; refresh_caches before cache-dependent use or
  coherent Board96 serialization. Never treat stale fast state as a
  coherent new start. Do not replace public full-state semantics
  with this fast contract.

## Adapter admission and cost contract

Certificate is only a live immutable borrow, not a durable proof.
is_same_borrow is only start/range identity (empty slice pointers
may coincide). Adapter must bind the exact native source identity,
snapshot/generation, record and variation path, coherent start,
null policy, decoded byte range and required validation coverage.
No cross-snapshot reuse, unchecked mutable external file mapping,
or reuse of staging buffer after admission. If stable immutability
cannot be guaranteed, use independently owned immutable decoded
bytes for the permitted lifetime or existing checked direct decode;
account for copy/allocation. Revalidate or checked fallback on
missing/stale/unproven provenance. No implicit certificate for
a native compressed stream or header. No blanket admission on
one-off queries. If mandatory validation spans annotations/tree/
physical record structure, a mainline certificate does not satisfy it.

Keep checked direct native execution as the control and likely
one-off path. Separate native decode, moves2 staging, admission,
cold end-to-end scan, warm replay and reuse costs, memory and
fallback. Preserve exact count/membership/order/witness/cancellation.
Do not claim the warm standard-mainline timing applies to ScidVault
end-to-end queries. Sanitized upstream benchmark result: matched
warm replay at 25K/100K/million-source was 19.3%/22.8%/6.37%
lower latency than official SCID, with certification excluded.
Million certificate setup 3.540–4.442s; 24-byte per-record
certificate capacity, not RSS. Optional poll evaluation +4.58%
paired admission latency. Cold leadership not established.

Default legacy primitive gates pass; research-enabled strict
primitive gates fail both Magic and PEXT. Correctness/platform
qualification is complete but this is not production acceptance.
No pin promotion or publication. Coordinator/provenance reviewer
must approve exact research source before Agent 4 imports it;
independent release reviewer must dispose of enabled gate and
approve any stable API/packaged release separately.
