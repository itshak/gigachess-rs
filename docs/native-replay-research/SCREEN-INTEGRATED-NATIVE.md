# Integrated native minimal replay and sequential cursor follow-up

Production disposition: HOLD; research only.

## Native integrated 25K result

Run 49249010651, successful smoke job, workflow source
efa087f9c4b180212a48f6281c750437d25411b6, library
7de4c1703befeb6c92853ac1ccddc7d6c0912214.
24,813 games, 1,648,660 plies; identical ordered UCI digest
4ae8c796c4800468. All direct event and intermediate FEN/final
refreshed Board96 parity, exact live byte range, snapshot identity.
30 paired blocks; raw rows retained.

| Arm | Median ms | Paired ratio to A | Paired ratio to SCID [CI] |
|---|---:|---:|---:|
| A borrowed fused | 39.075 | 1 | 1.27464 [1.27108,1.27653] |
| A2 identical | 39.069 | 1.00068 | 1.27508 [1.27012,1.27830] |
| B borrowed minimal | 36.112 | 0.92413 | 1.17863 [1.17593,1.17953] |
| C copied fused | 40.185 | 1.02932 | 1.31202 [1.30396,1.31814] |
| R borrowed separate | 50.986 | 1.30513 | 1.66205 [1.65819,1.66894] |
| P prepared minimal | 28.345 | 0.72668 | 0.92390 [0.92263,0.92717] |
| SCID GameView | 30.661 | 0.78454 | 1 |

B/A paired ratio 0.92413 [0.92245,0.92831]. The minimal kernel
reduces native latency 7.6% relative to the previous fused arm.
B still takes 17.9% longer than SCID by paired ratios; approximately
15.2% further reduction needed to reach equivalent native parity.
P is a diagnostic that excludes repeated native record retrieval.
P is 7.6% faster than SCID, but it is NOT a comparable native scan,
and no native parity claim is made. Median B-P difference ~7.77 ms
(~21.5% of B) suggests record retrieval/associated checks are a
substantial remaining opportunity. Not a proof of isolated causal
cost or of cursor performance. Prep verification, lookup, copy and
certification are excluded from the timed scans and measured separately.

## Admission failure and correction

Original runs 49249384069 and 49250227798 failed at exhaustive
admission test before timing. The fixture
4k3/8/8/8/8/8/4R3/4K3 w - - 0 1 illegally puts the side not to
move in check. The parser correctly rejected it. Failure logs and
partial artifacts preserved unchanged. This is a test fixture flaw,
not an observed mismatch of admission semantics. No timing accepted.
Corrected to rook d2; no library source changes:
- fast admission 2917c56797b6708f78ca1a3bc26b5fc03e68da7d
- isolated candidate 2e19b9816aa1472db2dac6d5247176e6a34e24c7
- workflow source bf7d8042be9029110af2b517e79e24ee501c2bf2
- corrected admission 49251005232
- corrected isolated 49251005036

Both corrected runs pending at this checkpoint. No fast admission
qualification or claim that it can replace full admission yet.

## Sequential native cursor and shared-start experiment

Inspection of pinned PlyByte source a41138aa9f818003b734ef548f39a02fa711e6d7:
`Pinned::borrowed_mainline` in unified_api.rs performs a header point
lookup, verifies header ID and ply count, then calls Tables::borrowed_moves
for a second LMDB point lookup and compact_record::borrowed decoding.
Existing opening preparation already uses matching ordered header and
moves cursors, validates keys/IDs, and checks cancellation.

New temporary CI-only patch generalizes that existing access pattern
to a diagnostic borrowed mainline visitor. It checks key alignment,
missing/orphan rows, record identity, ply-count decoding, cancellation
and immutable transaction scope; no change to stored schema or
production downstream repo. Benchmark asserts each cursor view
matches point-access ID, start and exact byte range. Compares:
- A/A2 shared-start certificate with native point lookup
- B shared-start certificate with sequential native cursor
- C copied-start certificate with point lookup
- P prepared shared-start views (diagnostic only)
- SCID native GameView
All ordered UCI output digests match, full event/FEN/Board96 parity
checked separately. Measures point/cursor access-only setup, certificate
preparation time, actual structure size and vector capacity. No claim
of production memory RSS or durable certification.

Workflow source 01c176fe4eeaa3630ad2fbe2e5a01cc5b609e50c,
run 49251367438, 25K and 100K. Library 2e19b9816aa1472db2dac6d5247176e6a34e24c7.
Full checked admission only in this diagnostic; experimental fast
admission is not relied upon. No production PlyByte changes.

The production PlyByte agent owns the general cursor or ordered-survivor
design, including deletion gaps, sparse ID selection, nonstandard starts,
variation and analysis eligibility, integrity failure behavior and
cancellation. The diagnostic dense fixture uses standard starts and
contiguous IDs only. Do not generalize its performance to sparse queries.
No full-index expansion, no encoding changes, no GPL source copied.

## Next acceptance gates

Recover 100K integrated results, corrected exhaustive admission and
isolated-kernel results, sequential cursor results; promote the selected
minimal kernel at million scale. Measure complete event, early stop,
no-event and actual ChessDB advanced consumer workloads. Retain checked
fallback, scope of proof, memory and admission cost; no release without
independent review and coordinator authorization.

## Integrated native 100K: successful promotion

Both jobs of run 49249010651 passed. Rich corpus contains
100,000 games and 6,717,385 plies; exact digest 6b6afd2db17db829.
Same candidate and source as smoke; 30 paired blocks, direct
event/FEN/final refreshed Board96 parity.

| Arm | Median ms | Paired ratio to A | Paired ratio to SCID [CI] |
|---|---:|---:|---:|
| A borrowed fused | 159.993 | 1 | 1.28530 [1.28434,1.28738] |
| A2 identical | 159.219 | 0.99553 | 1.27983 [1.27782,1.28045] |
| B borrowed minimal | 147.143 | 0.92037 | 1.18246 [1.18066,1.18500] |
| C copied fused | 163.749 | 1.02284 | 1.31431 [1.31284,1.31676] |
| R borrowed separate | 208.863 | 1.30568 | 1.67833 [1.67730,1.67962] |
| P prepared minimal | 115.870 | 0.72371 | 0.93037 [0.92935,0.93263] |
| SCID GameView | 124.457 | 0.77803 | 1 |

B/A 0.920365 [0.918544,0.921216], an 8.0% paired reduction
relative to fused. B/SCID 1.18246; about 15.4% further reduction
needed to reach native parity. Prepared view P is 7.0% faster
than native SCID but excludes repeated retrieval and is NOT a
comparable native scan. Difference B-P ~31.27 ms, 21.3% of B.
Reproduces the 25K evidence; no definitive attribution to a
single operation or guarantee of cursor improvement.
Preparation measurements vary with concurrent setup; verify
1.56-1.84 s, byte certification 0.43-0.87 s. No cold-query
or production admission claims. A2 drift ~0.45%, much smaller
than the observed minimal-lane improvement.
