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
1.2661; needs another ~21.0% reduction. New 100K job still executing
at this checkpoint. Setup verification, lookup, byte and word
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
