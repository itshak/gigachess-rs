# Issue 48 — exact attribution and bounded harness remediation

Owner/coordinator instruction: finish exact candidate attribution, million
SCID retry, macOS, cancellable admission; no speculative board work,
no blanket admission or dependency promotion. All three coordination
issues and latest comments read. Exact research candidate remains
471b176b758e68e63864be7d520d960a479e86ea, no changes to its source.

## Exact consolidated attribution 49361634912

Both diagnostic jobs SUCCESS, exact A/A3 published 76dab009, D/F
471b176b (disabled/enabled), 30 blocks each, all witnesses match.
A/A3/D .text byte-identical in all six executables (three per backend).
F .text differs from A but matches **exactly** the older isolated
2e19b981 F binaries in 49326766613 for all six executables.
Thus adding the consolidated replay code did not change these enabled
legacy executable text sections. Do not infer all data sections or
hardware timing are identical. Independent control intervals include
parity for the four following adverse cells.

| Backend | Cell | F/A | 95% CI |
|---|---|---:|---|
| Magic | see-square-en-passant | 1.00237 | [1.00017,1.00576] |
| PEXT | render-fen | 1.01440 | [1.00960,1.01729] |
| PEXT | see-replay-captures | 1.00549 | [1.00012,1.00955] |
| PEXT | see-replay-threshold-ge-zero | 1.00913 | [1.00619,1.01954] |

Prior Magic trusted/checked replay +2.71/+2.11% and PEXT promotion
SEE +1.80% from strict gate 49324756414 did not recur; retain all
historical adverse cells, no pass-by-retry. PEXT render-fen and
threshold SEE adverse behavior also occurred in earlier isolated
diagnostics. Empty feature control 49319058831 demonstrates source
algorithm changes unnecessary for timing regressions. Exact normalized
analysis: A3/D all blocks identical to A; F identical Magic board
447/455, geometry 458/460, witness 483/488; PEXT board 454/459,
geometry 460/463, witness 475/490. PEXT Board::to_fen and push_u16
706/131 instructions each: only normalized differences are 15 and
2 lea references (respectively) to __frame_dummy_init_array_entry
offset +0x418 vs +0x400. Remaining normalized operands identical.
This supports relocation/layout attribution but is not proof of
identical memory access or hardware timing. No attributable
source-algorithm regression fix identified. No random layout tuning,
no statistical threshold changes, no silent waiver. Independent
acceptance must decide disposition of research-enabled strict
failure. Recommend retain released 0.5.1 for production consumers
unless independent acceptance and owner authorize a new candidate.

Agent 2 actual consumer 49360173610 smoke/rich PASS. Selective
checked pre-move wins material and fragment/material 7.65/7.10%;
event lane E vs upstream-only U material +1.73% adverse,
fragment/material -2.57%; E vs B material +4.68% adverse,
combined neutral, OR +3.10%. Agent 2 prefers selective pre-move
without research dependency; agree retain published dependency.
This is an important scope-specific decision, not invalidation of
the qualified warm native replay benchmark. No downstream edits.

## Native million retry 49361419806

Receipt-path correction worked. Both imports, exact Compact
word roundtrip, independent Shakmaty oracle, targeted tests,
native adapter/SCID build and all five process setup parities
passed. Native sample rows contain exact 996160 games,
66636922 moves, digest a41ba9da8fa643a1 across both engines.
Failed at block 2 due to database read snapshot max age: all
five native processes report Error::Cancelled at same
db.read return after elapsed 120 seconds, matching pinned
PlyByte NativeOptions default max_read_age=120s. This is
benchmark transaction scope issue, not move corruption.
Preserve 14 partial timed rows and all setup evidence; only
two complete blocks, no qualified performance result.
Second complete block B=1296.516ms, SCID=1664.254ms is
illustrative only, not a 30-block estimate or acceptance.

Workflow b2e5f9167dfec3773e5cf52de24624e68b0653c7, run
49364172431. Exact same 471b176b, same corpus, sinks,
30 blocks. New isolated read-only million probe identical
algorithm except explicit bounded NativeOptions.max_read_age
1800 seconds, logged; keeps all cancellation/integrity checks,
same live immutable borrow. No production default or source
changes to PlyByte, no benchmark threshold changes. Longer
snapshot lifetime is solely for the isolated benchmark; not
a recommendation to change production read policy.

## Cancellable admission retry

49361991369 compile FAILED: helper returned Result<Undo,_>
where Result<(),_> required. Fix 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd
only maps successful Undo to unit; no semantic change.
Workflow e76cc2f2c2f56d56b0077d7e8fd44c376db642b3,
retry 49363950730. Preserve full failed logs. No new claim
until both targeted backends and 30-block atomic-poll benchmark
finish. No production adoption; coordinator approved evaluation
only. 471b176b remains frozen diagnostic pin.

## Remaining tasks and independent decision

- Complete 49364172431 native million, exact digest and costs.
- Recover 49361634881 macOS ARM contract, currently executing.
- Recover 49363950730 cancellation evaluation, no pin switch.
- Archive exact evidence, final API/provenance and independent
  disposition of enabled adverse cells. Source unchanged in
  original legacy APIs, but enabled nonregression still HOLD.
  Existing published dependency remains preferred by actual
  current downstream consumer evidence.
- Do not publish or merge, do not restart broad experiments.

## macOS ARM gate closed

49361634881 SUCCESS on exact 471b176b758e68e63864be7d520d960a479e86ea,
hosted macos-15, architecture arm64, full default/all-features release
tests and all-targets check. Complete platform contract now passes Linux
x86/ARM, Windows, macOS ARM and external Rust 1.88 consumer. Earlier
cancelled jobs retained. Enabled performance gate still HOLD.

## Cancellable admission corrected result

49363950730 SUCCESS (2b250ba6), both targeted backends, real 25K.
Plain admission 52.996ms, poll-enabled 55.511ms; paired ratio
1.045795 [1.043056,1.050343], A2 .991338 [.987974,.995376].
Correctness evaluation complete; report +4.58% cost, no blanket
adoption and no production dependency change. See ACCEPTANCE-CHECKPOINT.md.


## Final bounded engineering checkpoint

Read [ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md](ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md)
for the latest authoritative statuses. Native million run 49364172431
SUCCESS: 996,160 games, 66,636,922 plies, exact digest a41ba9da8fa643a1,
paired B/SCID .936317 [.935270,.938119], 6.37% lower latency.
Cancellable admission and macOS ARM completed. All bounded retries
closed. Strict enabled gate remains HOLD; no waiver. Preserve
released 0.5.1 for current production, research pin 471b176b,
separate optional 2b250ba6. No independent acceptance or publication.
