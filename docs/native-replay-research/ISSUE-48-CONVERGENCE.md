# Agent 1 — issue 48 convergence checkpoint

Authority: https://github.com/itshak/gigachess-rs/issues/48
and coordinator links forceply/chessdb#4, forceply/plybyte#14.
Read all three issues and newest comments. No production merge or
publication. No broad board experiments restarted.

## Frozen qualified research revision

Library 471b176b758e68e63864be7d520d960a479e86ea, exact published
baseline 76dab009047e4e852b204f230fa4eb25ac49e82c.
Keep this as the integration *diagnostic* pin until production
nonregression and independent acceptance. Agent 2's current actual
consumer test 49360173610 already distinguishes this upstream-only
control from actual event use; no replacement of production pins.

Both consolidated replay runs completed SUCCESS:
49324756391 rich 100K, 6,717,385 plies; 49324756406 projected
996,160 nonempty games, 66,636,922 plies, independent Shakmaty
digest a41ba9da8fa643a1. Complete original raw results archived
under evidence/<run>/completed, including original-artifact SHA256
manifest. Thirty paired blocks, exact intermediate parity.

| Workload | 100K A ms | 100K winner ms | 100K paired ratio | 1M A ms | 1M winner ms | 1M paired ratio |
|---|---:|---:|---:|---:|---:|---:|
| certified events chain/planes | 132.763 | 106.262 | .80047 | 1183.214 | 1021.489 | .86426 |
| positions reference/planes | 154.451 | 97.510 | .63152 | 1310.305 | 906.359 | .69134 |
| early positions | 21.831 | 17.584 | .80590 | 196.785 | 170.244 | .86460 |
| admission repeated/once | 228.749 | 225.722 | .98677 | 2141.624 | 2105.268 | .98324 |

These are within-revision controls, not cumulative gains or
cross-run absolute comparisons. 1M admission A2 drifts +1.08%
with CI excluding parity; admission benefit small, report control.
100K prefix checked B/A .72143/.70571/.79191/.76725; full
record observation C/A .71927/.74477/.74178/.81343. Full-record
tail benchmarks use no-op poll, not actual consumer cancellation.
Warm certificate setup separately ~357–359ms 100K, ~3.57–3.70s
million in demand harness. Timed admission lane differs from
setup, report separately. For one-off prefix, full cold admission
+replay is 1.218–5.347x the separate checked-prefix control
(does additional suffix validation); do not use blanket admission.

## Layout attribution and strict gate

Issue references successful layout run 49326766613. Inspect
arms.txt: D/F are **2e19b981**, not 471b176b. Therefore the
diagnostic cannot clear the consolidated enabled gate.
A/A3/D exact .text parity for each backend. Magic A3 trusted
replay +0.413%, D perft +2.093%, despite identical executable
text; F EP SEE +0.401% [1.00173,1.00882], F replay capture
SEE +0.085% [1.00009,1.00308]. PEXT no adverse CI cells
for any arm in that diagnostic. Earlier enabled flags remain
preserved and unresolved. No statistical rule or threshold
change, no retry-selected acceptance.

New exact consolidated layout attribution 49361634912, workflow
4fbb7dc3cd81f2f23bf913036e9c554dd06a7146; A/A2 same published,
A3 independent published build, D 471b176b disabled, F 471b176b
enabled. Both backends, exact witness, text/symbols/assembly,
30 paired blocks. Diagnostic only. Need actual attributable
fix or explicit independent coordinator disposition; not enough
to rerun until passing. macOS ARM contract retry 49361634881
on hosted macos-15, architecture asserted, same exact revision.
All prior cancelled jobs remain unqualified.

## Native million harness correction

Workflow 5ab1cd0a3c7457cfec051fff1f345fa037f6dd42 changes exactly
one directory transition after SCID import, before receipt check.
Both previous imports had succeeded; prior run failed before
timing. Retry 49361419806 on exact unchanged 471b176b. Verify
same ordered digest, count, complete parity and separate import,
verification, admission, point/cursor setup, warm scan costs.
No timing from failed run. No native million superiority claim
until successful result recovered.

## Admission and downstream contract

- Existing ValidatedReplayStart::new verifies coherent immutable
  Board96; certify_fast fully checks each LE word, framing,
  null policy and king safety. No certificate for malformed data.
- SharedStartCertifiedBytes binds borrowed start and exact byte
  range. is_same_borrow is only a live borrow identity check,
  not durable storage identity; especially empty slices may
  share addresses. Adapter must additionally bind record ID,
  snapshot/generation, exact variation path/start and null policy,
  reject stale/missing/unproven trust, and perform ordinary checked
  fallback. No cross-snapshot reuse or content hash alone.
- Post-event observer starts at one, position observer at zero.
  Actual rook/king endpoints and captured square may differ
  from encoded word. No pre-move substitution. Returned fast
  Board has stale caches after mutation; refresh before full
  Board96 or hash/checker-dependent consumer. Logical fields
  remain current. Do not reuse a stale Board as a coherent start.
- Checked prefix stops validation at Break; whole-record observer
  stops callbacks but validates suffix, poll before each word
  and terminal. Consumer error/cancel distinct from input errors;
  stage result until required scope succeeds. Existing driver
  error/cancellation ordering remains authoritative.
- Admission itself previously had no per-word cancellation poll.
  New narrow proposal aebabc84411782033cd17362f322ec4da56a97fb,
  research/native-replay-cancellable-admission, on exact 471b176b.
  Extract shared checked word helper; additive
  ValidatedReplayStart::certify_fast_with_poll using existing
  CheckedObservationError<E>. Poll before each word and terminal
  even empty, odd framing first, no partial certificate on
  error/cancellation. Exact immutable range and start unchanged.
  No changes to Board source or prior stable public API.
  Tests cancellation at every boundary, terminal/empty, malformed
  word/forbidden null, cancellation-vs-corruption precedence,
  distinct copy/start and final refreshed Board96 parity.
  Run 49361991369, workflow 19be7b3c013a6f918c8b88f5d18c4167ce8138f1:
  25K matched real corpus, 30 pairs no-poll vs actual atomic acquire
  poll, all targeted Magic/PEXT tests. No timing or pass yet.
  Proposed only; require coordinator API review and exact
  candidate regression before integration. Keep 471b176b frozen.

## Next decision

Recover four new runs and preserve outcomes. Focus on exact
consolidated enabled nonregression and actual consumer contract;
no additional speculative board variants. If layout attribution
cannot justify an attributable source fix, report that blocker
for independent review rather than random layout tuning. Native
million, macOS and optional cancellable admission remain pending.
No independent publication.

Subsequent exact attribution and harness remediation:
[ISSUE-48-ATTRIBUTION-AND-REMEDIATION.md](ISSUE-48-ATTRIBUTION-AND-REMEDIATION.md).


## Final bounded engineering checkpoint

Read [ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md](ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md)
for the latest authoritative statuses. Native million run 49364172431
SUCCESS: 996,160 games, 66,636,922 plies, exact digest a41ba9da8fa643a1,
paired B/SCID .936317 [.935270,.938119], 6.37% lower latency.
Cancellable admission and macOS ARM completed. All bounded retries
closed. Strict enabled gate remains HOLD; no waiver. Preserve
released 0.5.1 for current production, research pin 471b176b,
separate optional 2b250ba6. No independent acceptance or publication.
