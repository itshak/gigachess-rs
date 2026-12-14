# Foundation C — complete component ledger and reviewer submission

Operator/reviewer custody only. Not the independent author's input.

Baseline 76dab009047e4e852b204f230fa4eb25ac49e82c.
Frozen comparison B 471b176b758e68e63864be7d520d960a479e86ea.
Final proposed C 090da6ee8996f46b2850964a47636c47ce636fac,
tree 9fdd0e650f0f3a7f236fee15d9f301f8544ade95. C is a direct
baseline descendant through ad9f8651, 94974f03 and 090da6ee.
The final commit removes two duplicate inline(always) attributes,
and changes no other lines. Exact patch and per-member receipts accompany
this ledger. Review full C, not merely the source fragment clearances.

## Attributable origins

| C component | Origin / exact admitted B range or new reference glue |
|---|---|
| All pre-existing board/move/cache/replay APIs and code | Published baseline; unchanged |
| Cargo feature replay-foundation, replay::foundation module | New mechanical configuration/namespace, no dependencies |
| CertificationError and full checked admission | replay.rs 126–153, disposition 02 |
| Fast checked admission and shared-start admission helper | replay.rs 159–190, disposition 02 |
| Observer error/result types | replay.rs 235–246, within cleared 235–253, disposition 03; added derive |
| CertifiedBytes fields, checked and fast constructors, exact-borrow check | replay.rs 327–382, disposition 03 |
| CertifiedBytes reference event and full replay | replay.rs 421–453 |
| ValidatedReplayStart and its admission method | replay.rs 459–493 |
| SharedStartCertifiedBytes fields, constructors, identity | replay.rs 499–549 |
| SharedStartCertifiedBytes reference event replay | New straightforward reference iteration over exact immutable bytes, uses cleared board reference wrapper and published fast transition; targeted review |
| SharedStartCertifiedBytes position reference | replay.rs 589–604 |
| CertifiedMoves fields, checked constructor, full and reference event replay | replay.rs 631–675; comment neutralized |
| Checked prefix reference | New ordinary iteration with published MoveEvent and checked fast transition, no held optimized kernel; review exact glue |
| Whole-record checked reference | New ordinary reference observer, independent observation-stop state, published checked fast validation and already-cleared king-capture rule in suffix, cancellation and error contract; review exact glue |
| Private occupied role mapping | board.rs 3395–3405; disposition 02 |
| Private ordinary-state update | board.rs 3460–3481; new wrapper takes already-resolved inputs; no event/capture dispatch, no held caller |
| Checked special reference wrapper | board.rs 3532–3539; disposition 03; visibility/inline only |
| Canonical king endpoint projection | board.rs 3546–3559; disposition 03 |
| Certified special reference wrapper | board.rs 3562–3567; disposition 03; visibility/inline only |
| standard_reference_observations_and_binding | New test in tests/replay_foundation.rs, manually selected e4/d5/capture/Nf6, published legal event and full checked Board96 expectations; compares reference, fast, word/byte/shared admissions, identity and stop endpoints |
| framing_null_suffix_and_cancellation_contract | New test in same file, hand-selected legal prefix/illegal suffix, empty/null/truncation, explicit cancellation boundaries and result types; logical requirements and published moves |
| exhaustive_single_word_admission_parity | New test in same file; five manually selected start FENs, all 65,536 words with null permitted; independent full checked/reference control, exact refreshed Board96; not wholesale imported mixed test |
| occupied_roles_match_existing_lookup | New private unit test, deterministic selection from published legal moves, compares cleared mathematical leaf to published lookup |
| isolated_ordinary_state_update_matches_published_quiet_move | New private unit test, hand-selected e2-e4, exact refreshed Board96 against published transition |
| Formatting, inline and visibility attributes | Mechanical local integration; duplicate attributes removed in 090da6ee |

Original extraction verified all fourteen auditor range hashes against B;
cleared-fragments.json records the receipt. The new adapters and tests
were authored by the comparator-aware foundation assembler from approved
logical requirements and published/cleared reference APIs, NOT by an
independent replacement author. Independent reviewer must screen their
exact closure. The assembler has not supplied a disputed optimized
transition, rewritten it, or imported its dependent optimized entry points.

The separate role and ordinary mutation primitives are available to the
future author; currently private, intentionally not wired into a new
optimized move/event path. No speedup is attributed to unused primitives.
The current reference implementation is functional, not the future target.
No change to Board96, moves2, legacy public APIs, crate version,
Cargo.lock, LICENSE, THIRD_PARTY_NOTICES or UltraChess notice.
No new dependencies. Exact normal/build dependency resolution is also
being captured by hosted qualification. No package or merge authorized.

## Source export

Deterministic history-free tar.gz, generated from an explicit allowlist
of C source, build config, published docs/notices, and necessary tests.
91 regular files, 87 byte-identical to baseline and four changed.
No research history, comparator code, operator harness, raw benchmark
evidence, research docs, Git metadata, symlinks or external comparator
material. Published package documentation retains original attribution
and historical links; author must not follow upstream repository/history
links. Reviewer must independently screen exact archive and decide if
any published doc should instead be omitted. No claim of technical
isolation under shared debian identity; archive is review/operator-only
until approved and transferred alone to a separately scoped environment.

Local review archive:
 /home/debian/worktrees/gigachess-native-replay-evidence/clean-foundation-090da6ee/gigachess-foundation-source.tar.gz

source-receipt.json is complete per-file blob/hash/mode/size ledger.
candidate.patch is reviewer-only exact baseline-to-C diff.
Neither patch nor provenance audit references go to independent author.

## Additional targeted source-origin review requests

Not included in C. Please assess separately; do not delay the approved
source handoff for optional changes without demonstrated value:
- First-party Dec 11 known-side event lookup 4f0b02afd9da11ced073c5815679487c24a12b2b, src/move_event.rs only. Prior dated source antecedent is identified; isolated source clearance and earlier engineering disposition required.
- B replay.rs 716–730 word projection calling already cleared endpoint helper/published fast transition. Exact method has not been expressly cleared; request narrow closure review.
- Separate joint-promotion/castling reachability 552d3b35fd68c96c299b603318336bef2da4e259 and test qualification 1a65d47740e5eb60fa82d1606f62a0edfc7921c1. Mathematical research accepted previously; public adoption remains separately held.
- Optional polled admission 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd. Review isolated helper only, not held parent or mixed tests; defer absent consumer need.
These are requests for independent review, not an import or clearance.

## Review gate

Owner reports the external reviewer independently reproduced the five
targeted tests on 94974f03. Obtain immutable reviewer receipt and explicit
concurrence on 090da6ee, complete source/dependency closure and exact
source archive before handing it to the author. Source-package approval
is distinct from production/strict performance acceptance. No author
access to this repository branch, reviewer dossier or full evidence.

Preliminary hosted 94974f03 runs: contract 49402793579; four-arm
49403155634. Earlier C numbers must not be mislabeled as final-C results.
Preserve all adverse primitive cells including disabled builds with
identical executable text. Final exact-C platform/primitive and
expanded benchmark qualification is separate. Never waive gate.

Archive SHA256: 6be713e839d56ec90b8dd7d4e7bfefcec5f5466ab8634877462723943d572cd7
