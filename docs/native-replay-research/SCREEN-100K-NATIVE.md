# Completed 100K promotion and native SCID comparison

Disposition: **HOLD for production integration, qualified research gains**.

## 100K corpus, run 49244043781

Source 189a307973fedfed0b964e4847a87725b67fa297.
100,000 games, 6,717,385 plies. Exact common PGN SHA256
e174c249258ad2966f2bd0cf91b90ff2b558d8a28f553f720b9acbe26fd96ec8.
Event digest 6b6afd2db17db829, word digest 7fa8c32e5d1b772b.
30 paired blocks with raw samples, A/A2 and confidence intervals.
All jobs succeeded. Transition candidates are the original B1/B2/B3.
Median paired ratios are not identical to ratios of separate medians.

| Mode | A ms | A2 ratio | B1 ratio [CI] | B2 ratio [CI] | B3 ratio [CI] |
|---|---:|---:|---:|---:|---:|
| checked-fast | 153.984 | 0.99827 | 1.00101 [0.99205, 1.00876] | 0.95601 [0.94800, 0.96303] | 0.91184 [0.90772, 0.91562] |
| checked-full | 163.766 | 1.00172 | 1.01043 [0.99983, 1.01616] | 1.01572 [1.01001, 1.02527] | 0.99304 [0.98814, 0.99751] |
| trusted-fast | 94.989 | 1.00006 | 0.99634 [0.99226, 1.00472] | 0.98608 [0.98066, 0.99008] | 0.96701 [0.96394, 0.97449] |
| trusted-full | 130.637 | 1.00018 | 0.99761 [0.99243, 0.99958] | 0.99083 [0.98571, 0.99510] | 0.99384 [0.98690, 0.99810] |
| checked-fast-event | 212.356 | 1.00487 | 1.00408 [0.99923, 1.00873] | 0.94985 [0.94475, 0.95361] | 0.97621 [0.97228, 0.98531] |
| checked-full-event | 230.093 | 0.99740 | 1.00494 [1.00062, 1.01110] | 1.00401 [0.99181, 1.00791] | 1.01223 [1.00663, 1.02019] |
| trusted-fast-event | 151.433 | 0.99880 | 0.98932 [0.98682, 0.99332] | 0.98265 [0.97906, 0.98789] | 0.99337 [0.98521, 0.99712] |
| trusted-full-event | 174.118 | 1.00386 | 0.99665 [0.99177, 1.00197] | 0.99130 [0.98787, 1.00031] | 0.99695 [0.98941, 1.00259] |

B3 reproduces checked-fast gains, but checked-full-event paired ratio
1.0122 [1.0066,1.0202] remains a regression. Do not accept cumulative
B3 as a production default. B2 reproduces checked-fast event gains but
also has a checked-full word regression. B1 event gains are modest and
not consistently demonstrated for every workload.

### Demand-selected replay (536bdddb47558e2ac2fee56ab274b8113853276c)

Reference 145.7175655 ms, fused 104.0424005 ms, projected
103.6254575 ms. Paired fused ratio 0.714691 [0.710670,0.719006];
projection 0.712018 [0.708048,0.715197]. Reference p95
151.993340 ms, fused p95 107.908450 ms. Certification about
335 ms per process separately; full intermediate parity about 5 s.
The 25K and 100K paired results support promotion to the million-record
source, not publication. Reference uses the same candidate board
kernel but separate observation, not the published 0.5.1 binary.

## Same-host native scan, run 49244315361

Source 9547d55de2be956c2631f597ff026b5a714e22b3.
25K source projection retained 24,813 games, 1,648,660 plies.
All 30 paired blocks matched exact output digest 4ae8c796c4800468.
Official SCID revision 4a0d935680980ef135db089d7292bac18f76b1ca.

| Arm | Median ms | p95 ms | Paired ratio to A [CI] |
|---|---:|---:|---:|
| A copied certificate, separate event | 66.432 | 67.113 | 1 |
| A2 identical | 66.810 | 68.598 | 1.00458 [1.00166,1.01022] |
| B copied certificate, fused event | 52.191 | 53.263 | 0.78448 [0.78231,0.78602] |
| D direct trusted, separate event | 66.535 | 67.109 | 1.00316 [0.99980,1.00663] |
| SCID GameView | 39.080 | 39.454 | 0.58789 [0.58646,0.58954] |

B reduces native scan latency 21.6% vs A. B is 1.3355x SCID
by separate medians; about 25.1% further reduction required.
A2 shows small measurable drift, far below B's improvement.
A/B re-read records and compare exact move contents with certified
owned copies. D uses the already verified diagnostic fixture but
does not use the copies during timing. It is not an untrusted
production admission path. SCID opens each sample outside its
reported scan timer. No claim of parity for full Board96 state
maintenance versus SCID; output is the equivalent ordered UCI projection.
Verification+copy 402–444 ms; certification 143–147 ms separately
per Rust process. These are substantial costs, not free.
All Rust modes use the experimental candidate dependency as proven by
the archived Cargo tree. No production downstream repository changes.

## New work, dispatched

1. Borrowed exact byte certificate fdc2a8a18950b6b0464dba31d08607cabcc4930e.
   Temporary pinned PlyByte source accessor only inside CI. Within
   one read transaction, record views retain immutable byte ranges;
   certificates validate exact borrowed bytes, reject odd lengths,
   and preserve the copied start and null policy. Subsequent scans
   verify record ID by enumeration, standard start, pinned snapshot
   identity and exact fat-pointer equality of the live borrowed range.
   No cross-snapshot token or address-only durable proof. If identity
   fails, diagnostic aborts; a production checked fallback remains
   to be designed and measured. Compare copied and borrowed lanes
   against SCID at 25K/100K, with preparation separately accounted.
   Workflow source 78d3341cc9d785625d86542745fdc32856768c02,
   run 49247148678.
2. Million-record qualification, source
   cd83f93079497ed0c6ae75b2fffb461148cd4451, run 49247369606.
   Verify public standard-tier archive and native records, extract
   nonempty standard-start null-free mainlines directly from the
   immutable snapshot. Replay-only projection differs from the
   previous query-oriented PGN filter. Preserve excluded counts,
   source/word checksums and independent Shakmaty legal UCI digest;
   30 paired blocks, full intermediate parity, original fused
   candidate. Do not call this exactly one million replayed games
   until actual retained counts are known.
3. Minimal ordinary fused event kernel, implementation
   6644f5bf387808c1f065b625bcdc22eb2dbc65d2; experiment
   be94f692984e9e40cf267ff13ff4886fdeebde69, run 49247549858.
   No Undo on ordinary certified moves; special moves fall back.
   Compare full event identity (all event fields) and UCI sinks
   separately with A/A2. Initial correctness and timing pending.

All new work is research-only. No API freeze, no new crate release,
no downstream production changes. Remaining gates include actual
full-event performance, checked-path ablation, full unrelated primitive
performance gates, production trust/fallback, consumer performance
and independent reviewer acceptance.

## Checked fast path independent ablation

The checked-full-event regression in the cumulative B3 arm is not accepted.
To distinguish fast-path benefits and whole-binary code layout effects,
screen four additional source revisions, all excluding the B1 MoveEvent change:

| Arm in new screen | Exact revision | Change |
|---|---|---|
| B1 | 069f671fd32ccafe8eabe1ac4075d4c3c737ee33 | Exhausted castling rights shortcut only |
| B2 | 5a8ebffaf557546d2917f22fcadc2bae01cf9b51 | Validated mover reuse only |
| B3 | 764f95814d498954c4d1cc5f41b20987e99586c3 | Both plus ordinary fast kernel |
| B4 | 313eaab1abafed7e13e0fa63d5fb598931fa7f39 | B3 plus established pre-mutation hypothetical king-safety primitive; original special fallback |

Run 49248107631, workflow source
55e9d649f1446e984d37175abcfcc19619de26e4, dispatched on exact prior
25K corpus with A/A2 baseline controls, 30 paired blocks, per-arm
play-fast property, input-boundary and candidate-specific correctness tests.
Do not infer nonregression from unchanged full-checked source alone.
Retain candidates only after measured performance and independent correctness.

At this checkpoint, the new minimal-event targeted correctness jobs both
passed (Magic and PEXT); timing remains in progress. Million-record
fixture extraction and independent oracle step completed; paired timing
and full intermediate parity still in progress. Actual million-source
retained counts not yet retrieved from the artifact.
