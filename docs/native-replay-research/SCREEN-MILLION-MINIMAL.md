# Million-record promotion, minimal event lane and borrowed replay

Disposition: HOLD for production integration; original fused algorithm qualified
on the million-record research workload.

## Million-record source, original fused implementation

Successful run 49247369606, source cd83f93079497ed0c6ae75b2fffb461148cd4451,
exact library candidate 536bdddb47558e2ac2fee56ab274b8113853276c.

Verified all 1,000,000 native records; included 996,160, excluded 3,840
empty records, zero nonstandard starts and zero null-containing games.
66,636,922 plies; source archive member checksums in artifact.
Extracted word stream SHA256:
2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12.
Independent Shakmaty legal UCI projection digest a41ba9da8fa643a1.
All replay arms matched this digest, and every intermediate board FEN,
event and final refreshed Board96 matched checked reference replay.
30 randomized paired blocks.

| Arm | Median ms | p95 ms | Paired ratio to A [95% CI] |
|---|---:|---:|---:|
| A separate events | 2190.093 | 2216.735 | 1 |
| A2 identical | 2191.591 | 2209.586 | 1.00140 [1.00002,1.00282] |
| B1 fused | 1464.730 | 1484.551 | 0.66885 [0.66728,0.67074] |
| B2 projected | 1601.785 | 1614.664 | 0.73151 [0.72982,0.73355] |

Original fused achieves 33.1% paired reduction and ~45.5M plies/s.
Preparation certification ~5.96–6.12 s per process, independent parity
~71–72 s per process, separately measured. Native verify ~12.94 s and
extract total ~13.75 s. These are not included in replay timings.
Against A, certification alone takes ~8.3 saved-scan equivalents at
this scale; not an assumption that every search amortizes that cost.
A and B both certified; comparison is not a total-cost comparison
against a production checked baseline.

## Minimal event kernel, run 49247549858

Source be94f692984e9e40cf267ff13ff4886fdeebde69; implementation
6644f5bf387808c1f065b625bcdc22eb2dbc65d2. Targeted Magic and PEXT
correctness jobs succeeded. 24,813 games, 1,648,660 plies. Every
intermediate move event and FEN verified against separate event + full
checked replay, final refreshed Board96 checked. 30 paired blocks.

| Sink | A separate ms | B fused ms | C minimal ms | C/A paired ratio [95% CI] |
|---|---:|---:|---:|---:|
| UCI | 54.933 | 35.705 | 33.372 | 0.60747 [0.60657,0.60850] |
| Full event | 51.664 | 35.043 | 28.044 | 0.54232 [0.54163,0.54302] |

UCI digest 4ae8c796c4800468; full-event digest 373f6a410ddad152.
Full event sink consumes side, canonical word, mover identity, actual
source/destination, resulting role, capture identity and square,
rook relocation. Digest alone not a proof; direct parity above.
Minimal saves another ~20% relative to B in full-event median latency.
The full-event A2 drift ~0.8% is much smaller than C's gain.
Do not equate full-event throughput to SCID UCI throughput; sinks differ.

## Native borrowed bytes, smoke job 49247148678

Source 78d3341cc9d785625d86542745fdc32856768c02, exact borrowed
candidate fdc2a8a18950b6b0464dba31d08607cabcc4930e.
Same corpus and digest as earlier native 25K run. All 30 paired blocks,
direct event/FEN/final Board96 parity and checked admission.

| Arm | Median ms | p95 ms | Paired ratio to A [95% CI] |
|---|---:|---:|---:|
| A copied fused | 49.672 | 51.408 | 1 |
| A2 identical | 49.611 | 50.671 | 0.99007 [0.98753,1.00344] |
| B borrowed fused | 47.566 | 48.401 | 0.95425 [0.94789,0.96365] |
| R borrowed separate | 62.190 | 63.098 | 1.25297 [1.24091,1.26343] |
| SCID GameView | 37.570 | 38.055 | 0.75492 [0.74981,0.76123] |

B saves 4.6% paired native scan time relative to A, retains exact
live borrowed range and snapshot identity. B/SCID separate medians
1.2661; needs another ~21.0% reduction. 100K job subsequently completed; see below. Setup verification, lookup, byte and word
certification, copying and full parity recorded individually; all
arms prepared both certificate kinds to enable matched diagnostic.
Production byte-only mode would not need the copied certificates.
A certificate does not authorize stale or different snapshots.
No production API, published dependency, or persistent proof.

## New integration experiments

- Integrated candidate 7de4c1703befeb6c92853ac1ccddc7d6c0912214,
  combined borrowed and minimal. Workflow source
  efa087f9c4b180212a48f6281c750437d25411b6, run 49249010651.
  Native 25K and 100K, previous copied fused, borrowed separate,
  borrowed fused A/A2, borrowed minimal B and official SCID.
  Prepared-record diagnostic P removes repeated database record lookup
  only and must not be treated as a native scan. Direct intermediate
  parity and SCID-relative paired confidence intervals.
- Checked fast admission candidate bc6ce7788a327eebd9627b810cb7f81546813121.
  Retain start coherence, exact byte range and explicit null policy;
  checked play_fast per move, explicit rejection of enemy king capture
  because permissive FEN inputs may expose it, no duplicate event or
  per-ply hash/checker cache maintenance. Exhaustive 65,536-word
  admission result/error parity in eight distinct positions for each
  null policy, multi-move invalid suffix, stale start, and special
  moves. These tests are pending, not established. Same-corpus parity
  and 30 paired admission timings separately. Also promote minimal
  kernel at 100K with complete event and UCI sinks. Workflow source
  6953a4fc4317f7548bb2a979c12e9d8b257e78df, run 49249384069.

All experimental paths remain feature gated. No persistent trust
admission, stable API or downstream production changes are authorized.

## Native borrowed 100K: completed, scan nonregression not established

Both jobs of run 49247148678 succeeded. 100,000 games, 6,717,385
plies; exact digest 6b6afd2db17db829. Thirty paired blocks, exact
record bytes and all intermediate event/FEN parity.

| Arm | Median ms | p95 ms | Paired ratio to A [95% CI] |
|---|---:|---:|---:|
| A copied fused | 172.685 | 175.311 | 1 |
| A2 copied fused | 172.703 | 174.869 | 1.00039 [0.99860,1.00179] |
| B borrowed fused | 174.127 | 176.815 | 1.00873 [1.00745,1.00962] |
| R borrowed separate | 218.717 | 222.122 | 1.26635 [1.26425,1.26867] |
| SCID GameView | 131.324 | 131.692 | 0.76044 [0.75921,0.76122] |

B is 0.87% slower than copied fused, with stable A/A2. Borrowing
eliminates word-copy and equality work in its lane, but that
does not prove a speedup. It may alter locality; the cause of this
regression remains unmeasured. Verification 1.16–1.23 s,
byte admission ~439–444 ms, copied-word admission ~434–436 ms,
copy ~19–21 ms, lookup ~54–59 ms separately. Same-run native
B/SCID median ratio 1.326; approximately 24.6% further
latency reduction required. Do not select the borrowed path solely
for performance. Memory/layout and trust benefits remain relevant.

## Checked fast ablation: completed

Run 49248107631, source 55e9d649f1446e984d37175abcfcc19619de26e4.
Exact published A and independent A2; all five source arms passed
11 targeted correctness tests each. The full paired matrix is in
evidence/49248107631/summary.json (raw 30-block samples retained).
Paired latency changes vs A, negative is faster:

| Mode | Rights only | Mover only | Combined ordinary | + hypothetical safety |
|---|---:|---:|---:|---:|
| Checked-fast | -0.02% | -9.01% | -15.47% | -14.32% |
| Checked-full | +1.37% | +0.84% | +1.10% | +3.48% |
| Trusted-fast | -1.32% | -4.52% | -6.76% | -8.79% |
| Trusted-full | +0.20% | +0.23% | +0.16% | +0.64% |
| Checked-fast-event | -0.40% | -5.45% | -5.42% | -7.32% |
| Checked-full-event | -1.08% | +1.19% | +2.06% | -1.06% |
| Trusted-fast-event | +0.58% | +2.46% | +0.18% | -2.02% |
| Trusted-full-event | +0.08% | -0.58% | +0.28% | -1.01% |

Rights-only negligible checked gain. Mover reuse materially improves
checked fast; ordinary kernel compounds gains. Hypothetical king safety
improves checked event relative to ordinary but worsens checked word
relative to ordinary. Whole-binary regressions, including unchanged
full-transition paths, remain; do not assert a causal layout finding
without evidence. None of these arms qualifies as a production replacement.
Instead isolate the new feature-gated forward kernel on published source.

## Compact and isolated research candidates

Shared immutable start candidate abad7679adc330bd0f6f92dc6baf216d1fe0580a.
A shared-start certificate borrows the exact Board and byte slice instead
of copying Board96 per record. On a 64-bit host expected struct footprint
24 vs 112 bytes, 88 bytes saved per certificate (88 MB per million);
this is a layout calculation, not RSS measurement. Both borrows must
remain live. Test actual size, exact start and range identity, malformed
input and state parity. No persistent trust or cross-snapshot reuse.

Isolated candidate fcedc64df704b4d6ac4a444334b11abd60afef42 is
based directly on exact published 76dab009047e4e852b204f230fa4eb25ac49e82c.
Source changes to existing board/replay files and Cargo.toml are
insertions only. Existing public checked transitions and MoveEvent
implementation unchanged. The research minimal ordinary kernel uses
published checked separate-event/fast transition fallback for special
moves; no cumulative B1/B2/B3 default changes. Includes all research
certificates and fast admission alternative. Need new paired timing and
Magic/PEXT correctness, not inheritance of B3 timing. Workflow source
a576e2bb7806565889fbbe9efcaabb3503d55bd6. Release not authorized.
