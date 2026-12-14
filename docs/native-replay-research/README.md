# A01/A02: native forward replay — initial engineering checkpoint

**Disposition:** research only, HOLD for adoption. No publication.

Completed 25K transition and certified fused observation results, exact candidate identities and assembly findings: [SCREEN-25K.md](SCREEN-25K.md).

Completed 100K promotion, same-host native SCID comparison and subsequent experiment receipts: [SCREEN-100K-NATIVE.md](SCREEN-100K-NATIVE.md).

Authority: ForcePly PlyByte OpenSpec compact-native-index-and-replay,
f8984398fc78f1a658f95dd29f99bf8b50130d6d (all four documents read).
Development: aiserver as debian, isolated worktree
/home/debian/worktrees/gigachess-native-replay.
Published crate 0.5.1: v0.5.1 annotated tag
77d860fa7750a26a4ddac70a98a20f5616c75d9b,
peeled source 76dab009047e4e852b204f230fa4eb25ac49e82c.
Downloaded registry archive SHA-256
22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c,
matching the sparse registry and archive .cargo_vcs_info.json.
Existing Board96/moves2 ABI and API remain unchanged.

## Recovered external evidence

PlyByte 49236855636, source a41138aa9f818003b734ef548f39a02fa711e6d7,
original SCID comparator 4a0d935680980ef135db089d7292bac18f76b1ca.
Original evidence is preserved under evidence/49236855636 with a checksum manifest.
25K source projection retains 24,813 games, 1,648,660 plies; 100K retains all
100,000 games and 6,717,385 plies. Event/UCI digest 4ae8c796c4800468 and
6b6afd2db17db829 respectively. Same ordered outputs across replay arms.

100K Compact median ms: checked full 303.846905; checked fast 271.976618;
trusted full 231.645738; trusted fast 205.787094; SCID GameView 123.956559;
SCID owned 285.548816. Certification 707.926386 ms and transition parity
470.237185 ms excluded from timing. Trusted fast is 24.34% lower latency
than checked fast, still 1.6602x GameView. Raw-word 43.043852 ms uses a
different sink and is not isolated board transition cost.
Existing timing has five recorded samples per mode and no A/A2 control;
not an acceptance-grade causal ablation. SCID GameView differs in
validation, observation and maintained state, despite the matched ordered
UCI projection. No GPL code imported or transferred to ScidVault.

## Source inventory and dispositions

Source inspection is hypothesis generation only. All unmeasured effects
remain open; whole-kernel differences must not be misrepresented as isolated
component costs.

| Component | Current evidence / action |
| --- | --- |
| Move::from_word | Transparent const u16 wrapper; expected optimized away, inspect assembly |
| Board::play | Checked pseudo-legality, hinted full transition, hypothetical safety then rare rollback |
| Board::play_fast | Checked geometry, original re-resolved mover, post-make attack check and rollback; B2 reuses mover |
| make_move_fast | Independent cache-free body; B2 skip exhausted rights, B3 ordinary capture/quiet lane |
| make_move_unchecked / make_move_hinted | Full generic const specialization, side dispatch, existing ordinary kernels; preserve until measured |
| replay_moves2_trusted | Full-state unchecked loop, board copy, callback with ply0 and early break; existing contract caller-asserted |
| Pseudo-legality / king safety | Retained on untrusted inputs; compare checked, validate+fast and trusted; no individual causal conclusion yet |
| Piece lookup | Shared role planes and occupancy tests; B2 eliminates source re-resolution, B3 uses known enemy occupancy |
| Capture/promotion | B3 ordinary captures; EP/promotions/castling use original fallback |
| MoveEvent | B1 reuses decoded destination, capture helper shared with SEE; no weakened validation |
| Hash/checkers | Existing const-specialized full/hashed/checkered lanes; fast path intentionally leaves caches stale; compare same word sink, note differing kernel bodies |
| EP/castling rights | B2 skips rights after zero, B3 retains state updates; overlapping castling fallback retained |
| Undo | Inline fast and unchecked wrappers allow dead field elimination; must inspect actual assembly, no claim of win yet |
| Callback/cancellation | No per-move callback in first screen; still need separate matched callback/cancellation experiments |
| Board copy/init | Identical copied start in replay arms; still need independent measured initialization cost |
| ReachSignature | Existing home pawn, total men/pawns, per-role promotion budgets; don't duplicate. Stronger aggregate deficit bound and right identity proof are follow-up hypotheses |
| Incremental facts/epochs | Use existing MoveEvent for pawn/capture/promotion, derive rights deltas; ChessDB owns policy and branch scope. No API freeze. |

## Implemented cumulative arms

- A: published source 76dab009047e4e852b204f230fa4eb25ac49e82c.
- B1: fa65d305a91f0b508860dd598a1af0f9957e8738 — capture identity reuses decoded destination.
- B2: 871717b5a6ba721dfc6ac99e3902c8f2adfa57a8 — known mover and exhausted castling-right shortcut.
- B3: 3fdb0382f025628ae2958fcac54ae5b2c2e13aa3 — ordinary forward fast transition.
- Harness/correctness checkpoint f5f74dd46ca41d207c66bcc15ef3e19b055388d1.

Initial workflow 49241574928: magic and PEXT correctness completed successfully.
Performance screen still pending when this checkpoint was written.
No candidate claimed faster or qualified for production.

The harness reconstructs the exact prior 25K PGN and asserts its SHA-256
and counts; independently encodes canonical 16-bit words. Each executable
checks intermediate FEN and full Board96 parity before timing. Separate
processes A/A2 use the same binary; B1/B2/B3 differ cumulatively. All modes
are compile-time-specialized outside the timed loop. 30 shuffled blocks,
raw samples, median/p95, paired median ratios and deterministic bootstrap
intervals. Word sink compares transition arms; event sink matches previous
SCID UCI digest. Captured assembly is for later analysis; availability
probe alone is not a hardware-counter result. No direct same-run SCID
comparison in this first screen. No same-host external parity claim.

## Trust boundary and downstream contract

Do not replace ordinary checked production decoding. Existing trusted replay
only promises correctness given exact start and already validated words.
A prospective validated-stream token must bind an immutable borrow or owned
copy of exact words, exact coherent Board96 start, record identity and
snapshot generation in the storage adapter. Certification must reject malformed
words, illegal moves and truncated byte records before token construction;
null policy and explicit checked fallback must be specified. No hash-only
identity or cross-snapshot trust; checksum is corruption detection, not proof
of legality. Revoke admission on mutation or snapshot change. Measure token
creation separately and preserve early cancellation. Full-state lanes preserve
hash and checkers; cache-free results must never be used as fully coherent
Board96 or handed to full-state consumers without reinitialization.

A lower-cost UCI king-destination projection can be measured independently:
a certified ordinary word needs no full MoveEvent. Castling projection
requires canonical king-source + own rook destination and explicit
king-destination policy (Chess960 UCI convention may be rook-origin).
This is a proposed demand-selected output, not a replacement for MoveEvent.
For full events, consider deriving capture/castle facts from transition
outputs rather than looking them up again. No new production API yet.

ChessDB: test existing ReachSignature first, conservative branch-local
proofs, don't read stale caches. PlyByte: preserve verified immutable
snapshot/record identity, measure certification and database access separately.
CBVault: retain checked untrusted native decoder; evaluate qualified native
transition candidates only with paired format-specific regression gates.
No downstream production repository modifications made.

## Remaining gates

Analyze assembly and raw timing; reject regressions and inconclusive gains,
separate cumulative-arm effects (B2 bundles two small hypotheses).
Add matched demand-selected event/projection, undo observation, initialization,
callback/cancellation and hardware-counter experiments where supported.
Promote promising exact revision to 100K and 1M realistic corpora; reproduce
official SCID side-by-side with matched output/state and validation semantics;
test all platform/MSRV/consumer and unrelated primitive workloads.
Resolve substantial remaining gaps quantitatively, preserve rejected arms.
Independent review and owner approval before any production adoption.

Million-record evidence, minimal event and borrowed byte results: [SCREEN-MILLION-MINIMAL.md](SCREEN-MILLION-MINIMAL.md).

Research-only downstream interface and trust requirements: [DOWNSTREAM-HANDOFF.md](DOWNSTREAM-HANDOFF.md).

Integrated native minimal replay, rejected fixture, and sequential cursor experiment: [SCREEN-INTEGRATED-NATIVE.md](SCREEN-INTEGRATED-NATIVE.md).

Warm native parity and corrected isolated qualification: [SCREEN-NATIVE-PARITY.md](SCREEN-NATIVE-PARITY.md).

Checked single-pass results, existing primitive flags and demand-specific experiments: [SCREEN-CHECKED-PREFIX.md](SCREEN-CHECKED-PREFIX.md).

Million minimal, 100K checked prefix and role-plane/layout evidence: [SCREEN-MILLION-AND-LAYOUT.md](SCREEN-MILLION-AND-LAYOUT.md).

Native role-plane superiority, rejected checked ablation, feature control and full-validation observer: [SCREEN-NATIVE-PLANES-AND-FEATURE-CONTROL.md](SCREEN-NATIVE-PLANES-AND-FEATURE-CONTROL.md).

100K native superiority, full-validation success, rejected featureless remedy and exact consolidation: [SCREEN-NATIVE-100K-CONSOLIDATION.md](SCREEN-NATIVE-100K-CONSOLIDATION.md).

Consolidated default gate PASS, enabled gate HOLD, independent variant oracle: [SCREEN-CONSOLIDATED-GATE-CHECKPOINT.md](SCREEN-CONSOLIDATED-GATE-CHECKPOINT.md).

Standing issue #48 convergence: [ISSUE-48-CONVERGENCE.md](ISSUE-48-CONVERGENCE.md).
Contains exact completed 100K/million evidence, correction of old layout-run
identity, native million retry, macOS ARM retry and cancellable admission proposal.

Current consolidated reviewer entry point: [ACCEPTANCE-CHECKPOINT.md](ACCEPTANCE-CHECKPOINT.md).
The reproducible raw-evidence check is in research/native-replay-acceptance/verify.py;
current engineering result is evidence/acceptance-recomputed.json.


## Final bounded engineering checkpoint

Read [ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md](ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md)
for the latest authoritative statuses. Native million run 49364172431
SUCCESS: 996,160 games, 66,636,922 plies, exact digest a41ba9da8fa643a1,
paired B/SCID .936317 [.935270,.938119], 6.37% lower latency.
Cancellable admission and macOS ARM completed. All bounded retries
closed. Strict enabled gate remains HOLD; no waiver. Preserve
released 0.5.1 for current production, research pin 471b176b,
separate optional 2b250ba6. No independent acceptance or publication.
