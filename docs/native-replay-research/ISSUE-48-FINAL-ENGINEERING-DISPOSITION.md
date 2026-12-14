# Issue 48 — completed bounded engineering qualification

Authority: itshak/gigachess-rs#48, forceply/chessdb#4,
forceply/plybyte#14, OpenSpec f8984398fc78f1a658f95dd29f99bf8b50130d6d.
Read latest coordinator comments before this checkpoint. No speculative
board work or new benchmark dispatch. This closes the bounded engineering
evaluation, not independent acceptance or publication.

## Frozen source and final native result

Research candidate 471b176b758e68e63864be7d520d960a479e86ea.
Published baseline 76dab009047e4e852b204f230fa4eb25ac49e82c (0.5.1).
Official SCID 4a0d935680980ef135db089d7292bac18f76b1ca;
temporary comparator on PlyByte a41138aa9f818003b734ef548f39a02fa711e6d7.
Workflow b2e5f9167dfec3773e5cf52de24624e68b0653c7,
run 49364172431 SUCCESS. Exact verified one-million source, 996,160
nonempty standard mainlines, 3,840 empty excluded; no nonstandard or
null exclusions. 66,636,922 plies, word stream SHA256
2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12.
Independent Shakmaty standard SAN projection and UCI digest a41ba9da8fa643a1.
Both engines imported identical PGN, exact Compact moves2 reimport
matched byte-for-byte. All five native processes completed exact
event/FEN/terminal refreshed Board96 parity and identity checks.
All 180 paired raw rows (30 blocks, six arms) match exact record count,
move count and digest. No annotations/variation/query semantics or
cold equivalence claimed.

| Mode | Median ms | p95 ms | Paired ratio to A [95% CI] | Paired ratio to SCID [95% CI] |
|---|---:|---:|---|---|
| A cursor chain | 1363.381 | 1377.721 | 1 | 1.040623 [1.037556,1.042446] |
| A2 cursor chain | 1359.719 | 1375.785 | .999361 [.996236,1.001287] | 1.037855 [1.035324,1.040264] |
| B cursor planes | 1227.183 | 1236.724 | .900610 [.897931,.903482] | .936317 [.935270,.938119] |
| C point chain | 1681.380 | 1692.891 | 1.234582 [1.228755,1.237514] | 1.284184 [1.281196,1.286123] |
| P prepared planes | 1119.921 | 1137.353 | .823945 [.821008,.825344] | .855658 [.853782,.858262] |
| SCID GameView | 1310.550 | 1317.609 | .960962 [.959312,.963541] | 1 |

B: 9.94% lower paired latency than same-run cursor-chain, 6.37% lower
than SCID (1.068x throughput). Earlier certified native 25K/100K
ratios to SCID .806935/.771827. P omits database traversal and is not
the equivalent native comparator. A2 interval includes parity.
Do not extrapolate across other search workloads or claim that a
cold/admission-inclusive scan beats SCID. Both original failed runs
49324926443 (receipt path) and 49361419806 (snapshot max age) retained.
Only isolated benchmark read-age changed to a bounded 1800s, not
production default 120s; no production source/adapter change.

## Cost boundaries and provenance

Successful run setup across five separate processes: verification
11.288–13.132s, point setup .659–1.026s, cursor setup .149–.282s,
shared checked certification 3.540–4.442s, direct parity
34.588–35.197s. Setup single observations, not paired speed claims.
SCID import 10.649s, Compact reimport 996,160 records with separate
verification 6.406s. No comparable Compact import duration in
receipt; do not invent import speed ratio. Native benchmark timer
includes retrieval, identity/range checks and UCI sink, excludes
import/open/verification/admission/prepared views. Each certificate
24 bytes; 23,907,840 bytes of certificate array capacity per process,
not RSS, not full extra memory. No amortization crossover asserted
without a realistic reuse model. Exact start, borrowed byte range,
record ID, variation path, null policy and snapshot/generation must
all be bound by the adapter. Empty slice identity alone insufficient;
checked fallback required on missing/stale/unproven admission.
No durable proof or cross-snapshot reuse. Prefix break does not
validate suffix; full-record observer does; stage output. Fast cache
contract and initial endpoint semantics unchanged.

## Gate dispositions and dependency selection

| Gate | Final engineering disposition |
|---|---|
| Matched warm native A01 | PASS at 25K, 100K and million-source projection |
| A02 certified event/position and checked replay | PASS tested research lanes; exact 100K and million demand runs 49324756391/49324756406 |
| Independent Chess960/null/EP/promotion/cancellation | PASS 49326332828, 960 starts and 68,069 plies |
| OS correctness and Rust 1.88 external consumer | PASS Linux x86/ARM, Windows, macOS ARM 49361634881; prior cancellations retained |
| Default legacy primitives | PASS exact executable text and strict timing both backends |
| Enabled legacy primitives | HOLD: strict 49324756414 fails both backends; exact attribution 49361634912 diagnostic only |
| Optional cancellable admission | PASS bounded correctness/cost evaluation 49363950730, separate 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd, +4.58% paired atomic-poll cost; not selected |
| Reachability | Separate targeted research candidate; no automatic adoption |
| Checked role planes / general blanket transition / featureless remedy | REJECT per prior evidence |
| New stable API / release archive / downstream production | HOLD; no authorization or qualified archive |
| Actual shared ChessDB consumer | retain published GigaChess 0.5.1, selective checked pre-move preferred by run 49360173610 |

All requested bounded retries completed. Existing legacy source
unchanged, default text parity, and exact feature/layout controls
support layout attribution but do not prove absence of enabled
performance regressions. Preserve all 12 strict adverse cells and
four exact diagnostic adverse cells. Original enabled strict maximum
+2.71%; exact later diagnostic maximum +1.44%; no threshold relaxation,
no pass-by-retry, no attributable source-algorithm fix identified.
Independent reviewer and owner/coordinator must decide the remaining
gate. Do not mark it passed, merge, publish, or promote a research
dependency. No broad experiments authorized.

Engineering recommendation for coordinated production convergence:
retain released GigaChess 0.5.1; preserve frozen 471b176b as the
research/diagnostic pin and 2b250ba6 as optional separate admission
proposal. A future production selection requires explicit API approval,
exact enabled nonregression disposition, real consumer qualification,
and exact packaged archive qualification. No independent ACCEPT.

## Evidence custody and reviewer entrypoint

All original successful million artifact files archived under
evidence/49364172431/completed with SHA256SUMS-original-artifact.
Raw samples SHA256
03f6d595c8a51b04f2de5004f923b2996b7b2fc0d09ceb35d7ee9a8ebb4ec8e7.
Run research/native-replay-acceptance/verify.py against evidence.
Same-agent deterministic recomputation: eight suites, 2,550 raw rows,
85 arm/workload cells, 230 layout arm/workload comparisons, 819
artifact hashes, plus exact million oracle/import/source and setup
identity assertions. No discrepancy; not independent acceptance.
Strict-gate summaries remain preserved, not recalculated by this
script. Omitted compressed assembly remains in original artifacts
and server evidence, with hashes. See ACCEPTANCE-CHECKPOINT.md for
historical gate details and INDEPENDENT-REVIEWER-PROMPT.md for review.
This document supersedes all earlier pending statuses, not their
historical findings or acceptance restrictions.
