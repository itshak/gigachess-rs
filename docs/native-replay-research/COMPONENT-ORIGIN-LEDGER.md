# Sanitized implementing-agent component-origin ledger

Date: 2026-12-14 UTC.
Requested in itshak/gigachess-rs#48 by the independent provenance
reviewer at 21:14:24Z. Intended for an authorized external provenance
auditor, not a grant of access or clean-room eligibility. This contains
no external comparator implementation detail, comparator code,
disassembly, restricted artifacts or Room 1 material. The frozen
GigaChess source is unchanged.

## 1. Scope and evidentiary limits

The subject is 471b176b758e68e63864be7d520d960a479e86ea.
Published baseline 76dab009047e4e852b204f230fa4eb25ac49e82c,
GigaChess 0.5.1, remains the production control. Separate optional
admission 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd and reachability
1a65d47740e5eb60fa82d1606f62a0edfc7921c1 are not ancestors or
components of the frozen consolidation.

I declare that the research additions were implemented in the existing
GigaChess Rust source, from local board/move abstractions and the
specified chess semantics. No official SCID source text was copied into
these additions; no restricted ScidVault Room 1 material was used.
However, during the research I examined public official SCID
implementation architecture. I was not comparator-blind. I cannot
provide a verified exact time of that access, an access log delimiting
all exposure, or a contemporaneous per-component record proving that
every new design decision originated independently of that exposure.
Do not infer such records from later recollection, commit ancestry,
general applicability, or similarity/dissimilarity of source.

Git author and committer timestamps below are recorded UTC timestamps,
not independently attested wall-clock creation dates or proof of a
human author's identity. The relevant commits use the repository's
itshak Git identity; the implementing agent carried out the research.
The authorized auditor must verify chronology and any design-origin
claim from available original evidence outside Room 2. This declaration
does not substitute for that review.

## 2. Dated development and exposure chronology

| Recorded UTC date/time | Immutable record | What it establishes; limitation |
|---|---|---|
| Dec 11 06:27:12 | 76dab009047e4e852b204f230fa4eb25ac49e82c | Published first-party baseline and pre-existing implementations. Does not date original design conception. |
| Dec 14 07:41:05 | ForcePly OpenSpec f8984398fc78f1a658f95dd29f99bf8b50130d6d | Pinned A01/A02 requirements already specify demand-selected replay, checked/trusted comparison, lookup and Undo costs, immutable admission, board ABI and cache requirements. The program itself permits public comparator study outside ScidVault; this is not proof of a comparator-blind specification or author. |
| Dec 14 08:07:33–08:07:58 | fa65d305a91f0b508860dd598a1af0f9957e8738, 871717b5a6ba721dfc6ac99e3902c8f2adfa57a8, 3fdb0382f025628ae2958fcac54ae5b2c2e13aa3 | Early local lookup and ordinary-transition ablations. Recorded before the first explicit architecture-exposure statement identified in this research dossier, not necessarily before actual exposure. Blanket replacements later rejected. |
| Dec 14 08:13:47 | 62fb5f5ac1b0a80ef07d8051fa2d5d385a8d94da | Initial engineering evidence records public comparator baseline and no GPL transfer; no exact access timestamp. |
| Dec 14 08:15:43 | bd181875fff3ecb4a44cb3b92c923dcb32fa78bd | Certified demand-selected event/projection prototype on early research history. |
| Dec 14 08:19:54–08:19:55 | 552d3b35fd68c96c299b603318336bef2da4e259, 1a65d47740e5eb60fa82d1606f62a0edfc7921c1 | Separate reachability extension rooted in 0.5.1, not consolidated. |
| Dec 14 08:28:39 | 6926db0080fd95d36442edcefef0cdf907497a23 | Earliest explicit statement of comparator implementation examination identified in the engineering dossier. Exposure acknowledged by this recorded date; exact earlier time unknown. No comparator material is reproduced here. |
| Dec 14 08:44:13–08:47:03 | fdc2a8a18950b6b0464dba31d08607cabcc4930e, 6644f5bf387808c1f065b625bcdc22eb2dbc65d2 | Borrowed byte representation and minimal ordinary certified transition experiments, after documented exposure. |
| Dec 14 08:57:55–09:02:05 | bc6ce7788a327eebd9627b810cb7f81546813121, abad7679adc330bd0f6f92dc6baf216d1fe0580a | Fast checked admission and shared immutable start experiment. |
| Dec 14 09:03:20–09:07:54 | fcedc64df704b4d6ac4a444334b11abd60afef42, 2e19b9816aa1472db2dac6d5247176e6a34e24c7 | Isolated additive candidate directly based on 0.5.1, then corrected illegal test FEN. New branch ancestry does not erase prior knowledge. |
| Dec 14 14:53:35 | 4104bbd8b543d6794286b481add2058ef7c254df | Separate checked-prefix implementation. |
| Dec 14 15:00:52–15:01:15 | 6e67b733335a7ccfb1633a180a40a43653a4c747, 95598d18e62021b79d0e61716257e401dd393e68 | Certified bit-plane role decode, position-only and validated shared-start additions; tests. |
| Dec 14 15:18:52 | 1e7ecd82eb6616a7125fadcefab69d100fcd1785 | Separate whole-record observer with cancellation and distinct input/consumer errors. |
| Dec 14 15:39:05 | 471b176b758e68e63864be7d520d960a479e86ea | Frozen combined candidate on 95598d18; integrates checked chain and whole-record observer. |
| Dec 14 18:34:38–18:44:31 | aebabc84411782033cd17362f322ec4da56a97fb, 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd | Separate optional admission polling proposal and compile correction; not in frozen source. |

The five exact ancestral commits from 0.5.1 to frozen candidate are
fcedc64d, 2e19b981, 6e67b733, 95598d18 and 471b176b, in that order.
Side-branch chronology identifies prior design/prototype records,
not necessarily Git ancestors or byte-identical copies.

## 3. Per-component origin and admissibility status

Status terms:
- BASELINE: identifiable pre-existing published first-party code.
  This does not reopen the prior release's provenance acceptance.
- LOCAL BASIS DOCUMENTED: a concrete first-party primitive or
  logical requirement and dated new implementation are identifiable.
  This is a possible basis for external review, not proof of
  comparator-independent origin or Room 2 clearance.
- UNKNOWN: no independently established origin record for the new
  design, including comparator-influence uncertainty. Do not import.

All newly added components below remain on HOLD for ScidVault;
no new component is independently cleared by this ledger.

| Component / frozen source location | Attributable first-party basis and dated implementation | Origin assessment and uncertainty |
|---|---|---|
| Board96, moves2, existing checked/full/fast/hashed/checkered transitions, MoveEvent and trusted replay | Published 76dab009; existing Board and replay APIs; existing role/occupancy lookup and hypothetical king safety | BASELINE. Unmodified legacy source in frozen diff. Retain published package. |
| Feature and module boundary; certification errors | fcedc64d; pre-existing checked replay, Board96 validation, Rust feature/lifetime/error conventions; A02 | LOCAL BASIS DOCUMENTED. New API design after documented exposure, no independent contemporaneous design evidence. |
| Exact checked word certification, explicit null policy, copied coherent start; CertifiedMoves | bd181875 prototype, fcedc64d isolation; existing MoveEvent::from_validated, Board::play and replay_moves2_trusted | LOCAL BASIS DOCUMENTED. Certificate wrapper logically grounded in A02 and old APIs; independence not demonstrated. |
| Borrowed LE byte range; CertifiedBytes and SharedStartCertifiedBytes | fdc2a8a1 and abad7679, fcedc64d isolation; Rust borrowed slice, canonical moves2 and existing Board | LOCAL BASIS DOCUMENTED. Exact byte/range and shared-start ownership derived from local data/lifetime requirements; no proof of exposure-independent design choice. |
| Fast checked admission and validated shared start | bc6ce778, fcedc64d, 6e67b733; existing play_fast, coherent Board96 validation, explicit null/king capture policy | LOCAL BASIS DOCUMENTED. New optimization and contract not independently cleared. |
| Fused event generation and forward transition, including ordinary minimal kernel | bd181875, 6644f5bf, fcedc64d, 471b176b; A02 explicitly requests event fusion and unused Undo avoidance; existing local transition and MoveEvent semantics | UNKNOWN independent origin. Comparator exposure is particularly relevant to forward replay optimization; do not infer independent origin from functional equivalence or additive code. |
| Certified role-plane lookup | 6e67b733; existing mutually exclusive GigaChess role bitboards and role discriminants | LOCAL BASIS DOCUMENTED: Boolean role-discriminant evaluation is explainable from first-party representation. No prior dated derivation proving independent origin; UNKNOWN influence. |
| Actual special-move endpoints and fallback | bd181875/fcedc64d; existing MoveEvent::from_validated, make_move_fast, existing chess-rule code and A02 special-move correctness | LOCAL BASIS DOCUMENTED for reused semantics. New dispatch/projection remains unverified as to independent origin. |
| Position-only and early-stop observers | 6e67b733, 95598d18; existing replay_moves2_trusted initial endpoint and Flow contract; A02 demand selection | LOCAL BASIS DOCUMENTED. New fast position-only specialization unverified. |
| Checked prefix event kernel and observer | 4104bbd8, 471b176b; existing piece_code_at_color, checked legality and king safety, MoveEvent, local certified kernel | UNKNOWN independent origin of derived fused implementation; inherits the unresolved kernel provenance. |
| Full-record checked observer and fallible poll | 1e7ecd82, 471b176b; existing checked word validation, A02 corruption/fallback requirements and explicit observer/consumer error contract | LOCAL BASIS DOCUMENTED for validation semantics, but new implementation reuses unresolved checked kernel; cannot be cleared in isolation without dependency analysis. |
| Examples and test fixtures | fcedc64d, 2e19b981, 95598d18, 471b176b; authored legal chess cases, exhaustive word tests, local first-party reference calls | LOCAL BASIS DOCUMENTED. Tests verify correctness, not design independence. Separate oracle runs are evidence, not new runtime dependencies. |
| Separate reachability proposal | 552d3b35, 1a65d477; existing ReachSignature, conservation of pawns/roles, castling rights monotonicity | LOCAL BASIS DOCUMENTED mathematical rationale, no proven pre-exposure design record; separate exact-source review required. Not frozen runtime. |
| Separate cancellable admission | aebabc844, 2b250ba6; existing admission helper and full-observer error/poll contract | LOCAL BASIS DOCUMENTED, inherits unresolved certificate provenance. Not frozen runtime. |

Source boundary: 471b176b vs 76dab009 changes Cargo.toml,
src/board.rs, src/replay.rs, examples/native_replay_demand.rs,
tests/certified_replay_research.rs only. All changes are additions.
LICENSE, THIRD_PARTY_NOTICES and Cargo.lock unchanged; no new normal
dependencies. These facts support attribution of changed files,
not independent design origin or license/legal clearance.

## 4. What is independently established and what is not

Established from immutable first-party source: the baseline already
contains the board representation, canonical words, legal transition
and cache-demand machinery, MoveEvent and trusted replay interface.
The pinned specification predates the implementation commits.
The later performance, oracle and source-diff evidence establishes
measured effects and correctness within their stated scope.

Not independently established: the exact chronology of comparator
access, any contemporaneous independent design notes predating that
access for individual new components, whether an identified new
design was influenced by public comparator architecture, or absence
of implementation-derived influence. No author access-log or
pre-exposure proof is asserted. I have not searched restricted
workspaces, accessed Room 1 records, reconstructed comparator
implementation for this handoff or fabricated a chronology.

The closest candidates for a future isolated review are wrappers
whose semantics are fully specified in pre-existing local APIs
and independently checkable chess requirements. This is a review
suggestion, not a declaration of admissibility. In particular,
the ordinary fused kernel, its role lookup specialization and
dependent checked observer must not be cleared merely by removing
benchmark files or disabling the feature.

## 5. Next decision

The separate independent engineering verdict dd04f4d45e6fa6f4501c384302a0ca407a666416
accepts bounded research and holds shipping. The independent
provenance disposition in issue #48 at 21:10:29Z holds 471b176b
even with its research feature disabled. Both decisions remain
binding. Retain released 0.5.1. No experimental import into
ScidVault, no production pin changes, no publication.

An owner-appointed external auditor outside Room 2 must evaluate
the dated source records and any independently available original
development/access evidence; where independent origin cannot be
established, retain HOLD or arrange comparator-blind implementation
from approved logical requirements. Do not send comparator
implementation descriptions, code, assembly, full research tooling
or restricted artifacts to Room 2. This ledger is sanitized for
provenance coordination only. No further research is authorized
by its existence.
