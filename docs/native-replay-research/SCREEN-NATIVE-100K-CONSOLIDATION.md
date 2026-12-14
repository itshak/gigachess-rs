# Native 100K superiority and consolidated candidate qualification

Disposition: HOLD production publication. This is an engineering
research consolidation, not independent acceptance or API freeze.

## Native 100K role planes

Run 49318755421 both jobs successful, workflow fdb2c2d1c37d5e4fc4a85dcfc4228ce4b79b285d,
library 95598d18e62021b79d0e61716257e401dd393e68. Exact matched 100K:
6,717,385 plies, ordered UCI digest 6b6afd2db17db829. 30 paired blocks;
full event/FEN/final refreshed Board96 parity, exact pinned native
identity and range. Temporary adapter on a41138aa PlyByte; official
SCID 4a0d935680980ef135db089d7292bac18f76b1ca.

| Mode | Median ms | p95 ms | B/A or relative to A | Ratio to SCID [CI] |
|---|---:|---:|---:|---:|
| A cursor chain | 106.587 | 135.389 | 1 | .913746 [.904512,.931175] |
| A2 cursor chain | 106.886 | 119.861 | 1.002289 | .913146 [.908594,.920974] |
| B cursor planes | 90.070 | 94.736 | .838461 | .771827 [.768020,.780979] |
| C point chain | 132.468 | 134.915 | 1.233499 | 1.131998 [1.124988,1.141079] |
| P prepared planes | 83.331 | 89.759 | .780849 | .711651 [.707526,.716943] |
| SCID GameView | 117.028 | 120.174 | 1.094396 | 1 |

B/A .838461 [.829587,.852207], 16.15% lower latency than chain.
B/SCID .771827, 22.82% lower latency, ~1.296x throughput.
25K matched B/SCID .806935 (19.3% lower).
A setup verify 1040.56ms, point 71.77ms, cursor 23.13ms, shared
fast checked cert 251.14ms, parity 2813.61ms. Setup measured
separately, single sample per process; not part of warm native
scan. 24-byte certificate per record. P excludes traversal.
No complete-query, cold validation-equivalence, annotation or
variation leadership claim.

## Demand-specific 100K

Run 49318755411 successful, exact 95598d18. 100K, 6,717,385 plies;
events digest 99356ca718a1ad15; positions 06e03368425b26d6,
early ae49a7faddbe9a64. Full direct parity and counts, 30 blocks.
Position-only includes initial endpoint.

| Workload | A ms | B ms | C ms | Best paired ratio [CI] |
|---|---:|---:|---:|---:|
| Full event chain vs planes | 104.382 | 82.848 | — | .793358 [.792999,.794144] |
| Positions reference vs chain vs planes | 119.166 | 98.447 | 81.578 | .685080 [.684363,.685858] |
| Early positions | 18.250 | 15.130 | 14.242 | .781781 [.777322,.784463] |
| Fast admission repeated vs once | 184.269 | 179.715 | — | .973241 [.969782,.979196] |

20.7% incremental event reduction beyond minimal chain; 31.5%
positions reduction vs existing fast transition; 21.8% early;
2.7% one-time start validation reduction. Accept for consolidation,
not publication. 25K and 100K native evidence support certified
planes; checked-plane branch remains rejected.

## Full-record validation with early observation stop

Run 49320230333 successful, exact 1e7ecd82eb6616a7125fadcefab69d100fcd1785.
25K, 24,813 games, 1,648,660 source plies; every arm fully validates
each game, equal observation digests/counts. A/A2 existing checked
observer with full suffix, B new checked tail, C minimal tail.
Magic/PEXT tests include malformed suffix, null, cancellation,
consumer errors, terminal board, exhaustive suffix word comparisons.
Matched prefix event/FEN and terminal refreshed Board96 parity.
30 paired blocks.

| Mode | Observed plies | A ms | B ms | C ms | C/A paired [CI] |
|---|---:|---:|---:|---:|---:|
| All positions | 1648660 | 59.286 | 42.387 | 42.364 | .715436 [.713840,.717385] |
| First matching position | 1428621 | 57.914 | 42.638 | 42.768 | .739008 [.737199,.740483] |
| First rook capture | 1097791 | 56.179 | 44.859 | 41.952 | .746193 [.745197,.746776] |
| First 12 plies | 295416 | 49.178 | 44.562 | 40.946 | .832604 [.831595,.833271] |

C/A reduction 16.7–28.5%. B marginally better on first matching
position (B/A .735781), C better for capture and bounded prefix.
Both kept as research options, no universal tail selection.
No admission cache; every word checked. Timed poll is a no-op,
so do not claim measured cost of real cancellation polling.
Callback error/cancel semantics and staging documented; no change
to existing driver policy. No validation-scope conflation with
checked-prefix-only measurements.

## Featureless strict gate: rejected as sufficient remedy

Run 49320748915 failed both strict jobs, exact
4d977b586a0ae35066f865f394aa6e1e2417e912. Targeted tests and full
witness parity passed; Cargo.toml exactly equals published manifest.
All six tested executable .text hashes nevertheless differ.
Removing only feature identity is insufficient to guarantee existing
primitive code/timing parity. Flags:
PEXT make-undo 1.002861 [1.001116,1.005564];
Magic checked-replay 1.012604 [1.009649,1.017815];
Magic see-square-ordinary 1.010541 [1.003414,1.018128]
(A2 itself 1.013739 [1.005076,1.022723]);
Magic see-square-complex 1.010865 [1.000327,1.022543].
No gate relaxation. Preserve failure and controls. Featureless
branch not selected for consolidation. macOS retry 49319058652
cancelled before execution, no macOS qualification. Hosted runner
availability unresolved; do not use owner's Mac as development host.

## Exact consolidation and new qualification

Research branch research/native-replay-consolidated revision
471b176b758e68e63864be7d520d960a479e86ea.
Based on 95598d18, incorporates checked chain and full observer
from 1e7ecd82. Shares ordinary known-role transition, retains
certified planes for certified position/event lanes only. No
checked-plane adoption. No featureless adoption. All existing
public production src functions unchanged in source diff: additions
only (255 board.rs lines, 617 replay.rs lines), experimental
Cargo feature, tests and example. Exact behavior/performance must
be requalified after composition. Do not infer qualification
from constituent results.

Workflow bfce1364491c1cd4f70531d903603717ade8188b:
- 49324756391: 100K demands, prefix and full-record observer,
  exhaustive Magic/PEXT targeted tests, same exact source corpus,
  independent pairs and parity; no reuse of constituent timings.
- 49324756406: million-source role-plane demand screen, exact
  projected bytes and independent Shakmaty oracle, complete
  intermediate parity and 30 paired blocks. 
- 49324756414: existing strict primitive gate, Magic/PEXT each
  with research enabled and disabled, exact executable text and
  correctness witness; full platform and external MSRV checks.

Workflow cd772ac579cc4d285c46d03c1a7bff74abaaa177:
- 49324926443: new million-source native SCID comparison.
  996,160 nonempty standard legal games, 66,636,922 plies,
  exact word SHA256 2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12.
  Independent Shakmaty legal replay emits standard SAN PGN,
  verifies ordered UCI digest a41ba9da8fa643a1. Import identical
  PGN to Compact and SCID5, verify Compact raw moves2 stream
  byte-for-byte and exact count; same native paired cursor harness
  with 30 blocks and direct intermediate event/FEN/Board96 parity.
  Projected standard mainlines, not original annotated database.
  Separate verification/admission/import timings; warm native
  comparison, no cold or full-query claim. Runner disk and import
  constraints may affect feasibility; preserve any failure.

All new runs pending at checkpoint. No production adoption,
downstream changes, or publication. Strict nonregression unresolved.
Independent reviewer must verify exact consolidated results, rejected
arms, and residual timing attribution before any acceptance.
