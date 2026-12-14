# Warm native parity, isolated kernel and checked admission promotion

Disposition: HOLD production publication; warm dense native scan
practical parity demonstrated for the exact research workload.

## Sequential native record traversal (run 49251367438)

Workflow source 01c176fe4eeaa3630ad2fbe2e5a01cc5b609e50c,
isolated library 2e19b9816aa1472db2dac6d5247176e6a34e24c7,
temporary adapter on pinned PlyByte a41138aa9f818003b734ef548f39a02fa711e6d7,
official SCID 4a0d935680980ef135db089d7292bac18f76b1ca.
Both jobs passed. 24,813 games/1,648,660 plies and
100,000 games/6,717,385 plies. Ordered UCI digests
4ae8c796c4800468 and 6b6afd2db17db829 respectively.
30 paired blocks; all direct event/FEN/final refreshed Board96
parity, same native byte range and start for point and cursor views.

| Arm | 25K ms | 100K ms |
|---|---:|---:|
| A point/shared start | 45.664 | 150.933 |
| A2 identical | 46.117 | 151.020 |
| B cursor/shared start | 37.310 | 125.635 |
| C point/copied start | 48.047 | 153.227 |
| P prepared/shared start | 35.795 | 117.935 |
| SCID native GameView | 39.120 | 125.053 |

B/A 25K 0.81837 [0.81596,0.82237], 100K 0.83204
[0.83096,0.83319]. B/SCID 25K 0.95336 [0.95011,0.95980],
100K 1.00406 [1.00322,1.00573]. Thus 4.7% lower latency
at 25K and 0.4% higher at 100K, statistically slightly behind
at 100K. Practical warm native scan parity only; not strict
100K victory, cold query parity, or universal native search
parity. Includes actual native ordered header/move cursor
retrieval and record checks. P excludes retrieval, not the
equivalent native comparison. Setup verification, certificate
admission, and parity measured separately and excluded.

A setup access-only 100K point ~47.13ms and cursor ~10.10ms
single sample (not causal estimate of steady scan latency).
Source setup times varied during concurrent prep; raw files retained.

Actual 64-bit token layout **128 B copied-start, 24 B shared-start**;
previous expected 112 B was wrong because of actual alignment/padding.
Capacity equals record count in reported vectors. 104 bytes/token,
81.25% reduction; 104 MB per million for the token array alone.
Not total RSS. Point copied/shared paired ratio C/A 1.05661
at 25K, 1.01517 at 100K. Compact tokens use live immutable
borrows and cannot authorize a different record or snapshot.

Cursor is a temporary diagnostic. Full point-vs-cursor range and
start parity, missing/orphan row checks, key alignment and cancellation.
Only dense contiguous standard-start fixtures, not sparse selections,
deletions, rich analysis or branch records. No production PlyByte edits.

## Admission and minimal kernel promotion (run 49251005232)

Corrected source 2917c56797b6708f78ca1a3bc26b5fc03e68da7d;
workflow bf7d8042be9029110af2b517e79e24ee501c2bf2.
Both tiers and Magic/PEXT exhaustive admission tests passed.
No timing from failed original FEN fixture is reused.

| Mode | A median ms | B/C median ms | Paired ratio [95% CI] |
|---|---:|---:|---:|
| 25K full -> fast admission | 55.956 | 33.974 | 0.60873 [0.60645,0.60988] |
| 100K full -> fast admission | 337.294 | 206.691 | 0.61280 [0.61122,0.61384] |
| 100K separate -> minimal UCI | 227.319 | 138.358 | 0.60931 [0.60801,0.60978] |
| 100K separate -> minimal full event | 217.780 | 137.551 | 0.63191 [0.63136,0.63273] |

Full event digest b26e59b7f1f3c7c4, UCI 6b6afd2db17db829.
Existing cumulative research transition source; don't transfer
these timings to the isolated production-baseline candidate.
Fast admission remains an experimental proof mechanism, not a
durable storage contract. Admission has a nonzero full-stream cost.

## Isolated published-baseline screen (run 49251005036)

Exact 2e19b9816aa1472db2dac6d5247176e6a34e24c7 based on
published 76dab009047e4e852b204f230fa4eb25ac49e82c.
All original public transition source unchanged; additions
feature gated. Magic/PEXT tests passed, 30 paired blocks.
Full event digest 373f6a410ddad152; UCI 4ae8c796c4800468.

| Mode | A median ms | B/C median ms | Paired ratio [95% CI] |
|---|---:|---:|---:|
| Full -> fast admission | 64.195 | 45.409 | 0.71195 [0.70913,0.71533] |
| Separate -> minimal UCI | 44.640 | 28.195 | 0.63150 [0.63094,0.63253] |
| Separate -> minimal full event | 42.514 | 25.674 | 0.60313 [0.60235,0.60397] |

Selected isolated library for further promotion. Do not claim
unchanged source implies whole-binary performance neutrality:
existing strict paired primitive gate remains mandatory.

## New work

- Million-source minimal promotion source
  793d9093a6ebe20bc087f198055a92fc9281d0c5, run 49314541787.
  Exact prior source projection and word SHA256, Shakmaty oracle,
  complete intermediate parity, A/A2/fused/minimal, full-event and UCI.
- Checked single-pass prefix implementation
  4104bbd8b543d6794286b481add2058ef7c254df, tested source
  2832fde9b2ee1fbe79014e60dda9765c57d36660.
  Same ordinary minimal transition with known mover; pre-mutation
  pseudo-legal and hypothetical king-safety checks. Special moves
  delegate to checked event+play_fast. Exact byte framing/start
  validated; null policy/error ply explicit. Successful prefix
  callbacks do NOT validate an unread suffix. A later error may
  follow successful earlier callbacks; consumer must stage results.
  No persistent certification granted. Full event/FEN/Board96
  parity plus exhaustive word and malformed suffix tests pending.
  25K/100K four query-like modes, reference checked A/A2, single
  pass B, warm certificate W, cold fast certification+replay C.
  Identical output digests and observed plies per mode, 30 blocks.
  Workflow f3c20c8307cbe20f65d6badd030abc88908010d3, run 49314873854.
  Not actual ChessDB queries or validation-equivalence for
  queries that must validate unread suffixes.
- Independent platform, declared MSRV external consumer, and
  unchanged primitive regression gate for isolated library:
  workflow 674ed7886bb59f419d47105c37108cd696f58e9d.
  Full default/all-feature test on Linux x86/ARM, macOS, Windows;
  Magic/PEXT 30 paired public primitive workloads against exact
  published source, exact full witness, strict existing gate.
  No package publication.
