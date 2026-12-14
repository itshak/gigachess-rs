# Agent 1 — independent acceptance checkpoint

Engineering evidence package, not an independent verdict. Authority:
itshak/gigachess-rs#48, forceply/chessdb#4, forceply/plybyte#14 and
the original compact-native-index-and-replay OpenSpec at f8984398.
Latest coordinator instruction: bounded remediation only. No production
merge or publication. No further speculative board work.

## Exact scope

- Published source 76dab009047e4e852b204f230fa4eb25ac49e82c, 0.5.1.
- Frozen consolidated research 471b176b758e68e63864be7d520d960a479e86ea.
- Separate cancellable admission correction 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd,
  not selected or accepted. No change to the frozen candidate.
- Separate reachability 1a65d47740e5eb60fa82d1606f62a0edfc7921c1,
  not silently included in consolidated candidate.
- Board96, moves2, prior production source and stable APIs unchanged:
  baseline-to-consolidation diff 1747 added lines in five files,
  no removed lines. Rust MSRV 1.88 and existing dependency contract.
  Experimental feature replay-research=[]; no new normal dependency.
  Do not expose experimental APIs as stable. A later production
  selection must explicitly freeze the public API and separately
  qualify the packaged archive; path-dependency MSRV test alone
  is not a release archive test.

## Recomputed evidence

Run from research repo:
`python3 research/native-replay-acceptance/verify.py docs/native-replay-research/evidence`

Result: evidence/acceptance-recomputed.json. Same-agent engineering
recalculation, not an independent reviewer. Checks six completed
paired suites, 2,280 raw timed samples across 76 arm/workload cells,
30 unique blocks per cell and complete shuffled ranks. Recomputes
median, p95, paired median ratios and deterministic bootstrap CI
using original scripts' seeds. Native rows also require common
record/move counts and digest. For demand/checked suites, original
harness enforced digest/count parity; archived rows contain only
timings, so rely on separately preserved oracle and actual CI.
Exact consolidated layout: 230 arm/workload comparisons across
two backends, raw TSV sample values/signatures match reported
samples, recompute paired ratios and CI, exact full witnesses.
780 present artifact file hashes checked against archived manifests;
omitted compressed assembly listed explicitly, remains on server
and GitHub artifact. Strict-gate summaries preserved, not recomputed
by this script. Zero discrepancies in these checks.
No new benchmark execution, threshold or timing interpretation change.

## Qualification and dispositions

| Area | Evidence | Engineering disposition |
|---|---|---|
| A01 SCID matched warm replay | 49318755421, 25K/100K, same output; B/SCID .806935/.771827 | PASS in tested scope |
| A01 million native | 49324926443 failed receipt path; 49361419806 failed snapshot max age after parity, two complete blocks only; 49364172431 retry | PENDING, no qualified million native speed claim |
| A01 causal profile | prior assembly, perf_event_paranoid=4, exact layout controls | Partial: no isolated hardware-counter claim |
| A02 certified events, position-only and early | 49324756391, 49324756406 exact consolidation | PASS research lanes |
| A02 checked prefix, whole record observer | 49324756391, 100K, different validation scopes | PASS research lanes, not same work across scopes |
| Checked role-plane alternative | 49319058702 slower all four cells | REJECT |
| General public transition ablations | 49248107631 mixed gains/regressions | REJECT blanket replacement |
| Featureless remedy | 49320748915 strict both failed | REJECT |
| A03 conservative reachability | 49243111569 separate candidate | PASS targeted research, downstream proof required |
| A04/A05 query policy and ordered cursor | consumer agent evidence; temporary native comparator | Driver responsibility, no production adapter edit |
| Chess960, null, EP, promotion, cancellation | 49326332828 independent oracle, both backends, 960 arrangements, 68,069 plies | PASS exact consolidated |
| Platform correctness | 49324756414 Linux x86/ARM, Windows, MSRV; 49361634881 macOS ARM | PASS |
| Default primitive gate | 49324756414 Magic/PEXT, all six text hashes same as published | PASS |
| Enabled primitive gate | 49324756414, 49361634912 | HOLD, no waiver |
| Admission with real polling | 49361991369 compile failure corrected by 2b250ba6; 49363950730 retry | PENDING |
| Production consumer | ChessDB actual 49360173610, selective checked favored; no experimental pin | retain published 0.5.1 |
| Stable API/package acceptance | coordinator, independent reviewer, exact production candidate and archive | HOLD |

## Required independent reviewer decisions

1. Verify source/corpus/benchmark identities against original receipts;
   inspect all SCREEN-* and ISSUE-48-* history, latest exact attribution
   and raw evidence. Recompute the paired statistics with the provided
   verifier and independent code as appropriate. Review compressed
   assembly from original artifacts and hashes, not omitted copies.
2. Preserve the 12 original enabled strict adverse cells and the four
   later exact diagnostic adverse cells. Do not conflate a diagnostic
   SUCCESS with release gate PASS. Earlier older isolated attribution
   and consolidated attribution use same enabled legacy executable
   text, not necessarily same complete binary/data or timing. No
   attributable source-algorithm fix identified. Distinguish observed
   relocation from proof of hardware causation. Do not waive.
3. Verify exact admission/record/start/snapshot provenance and checked
   fallback. A certificate is only a live immutable borrow, not a
   durable identity. Require correct null policy, corruption handling,
   variation-start identity, cancellation precedence and staged results.
   No prefix-only success used to prove unchecked suffix. Fast board
   stale caches cannot escape into cache-dependent operations without
   refresh. Review docs/hand-off and actual consumer proof.
4. Validate two outstanding retries only from completed evidence.
   Million comparator retains 30 blocks, exact ordered UCI sink and
   both engines' counts, parity and imports. Read-only immutable
   diagnostic snapshot limit is 1800s; default 120s and production
   cancellation unchanged. Admission variant must pass compile/tests,
   quantify real poll cost and separately qualify any selected pin.
5. Issue ACCEPT/HOLD/REJECT by lane and integrated candidate, with
   explicit remaining blockers and dependency decision. A decision
   to keep published 0.5.1 is distinct from accepting research API.
   Do not imply approval of the research-enabled gate or production
   package. No publication. No new speculative work unless the
   independent review identifies an attributable blocker.

Current engineering recommendation: retain 0.5.1 for the coordinated
production release; retain qualified 471b176b as a research/diagnostic
pin. Pending results and independent disposition may change that
recommendation only with explicit owner/coordinator authorization.

## Subsequent completed cancellable-admission result

49363950730 SUCCESS, exact 2b250ba65cff750cec1fe3d15bf84dabe1dc9ebd;
workflow e76cc2f2c2f56d56b0077d7e8fd44c376db642b3. Targeted
Magic/PEXT exhaustive tests passed; exact 24,813 games and 1,648,660
plies, 30 paired blocks with actual atomic Acquire polling.

| Mode | Median ms | p95 ms | Paired ratio [95% CI] |
|---|---:|---:|---:|
| Plain admission A | 52.996 | 55.010 | 1 |
| Plain admission A2 | 52.473 | 53.653 | .991338 [.987974,.995376] |
| Cancellable admission B | 55.511 | 56.524 | 1.045795 [1.043056,1.050343] |

Poll-enabled admission costs +4.58% paired latency (2.515ms absolute
difference of medians on this corpus); A2 has -0.87% drift, explicitly
retained. This is cost of the whole poll-enabled lane, not isolated
atomic hardware instruction cost. No-op observer timings cannot
substitute for this measurement. Optional API evaluation PASS for
correctness and measured cost, not an optimization win and not a
stable production API. Use only if actual cancellation contract
requires it; coordinator selection and exact nonregression remain
necessary. No blanket admission, no replacement pin.
Raw evidence check expanded to include this seventh paired suite
(90 more rows). Current reproducible JSON records updated totals.


## Final bounded engineering checkpoint

Read [ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md](ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md)
for the latest authoritative statuses. Native million run 49364172431
SUCCESS: 996,160 games, 66,636,922 plies, exact digest a41ba9da8fa643a1,
paired B/SCID .936317 [.935270,.938119], 6.37% lower latency.
Cancellable admission and macOS ARM completed. All bounded retries
closed. Strict enabled gate remains HOLD; no waiver. Preserve
released 0.5.1 for current production, research pin 471b176b,
separate optional 2b250ba6. No independent acceptance or publication.

## Complete strict-gate offline audit

[STRICT-GATE-OFFLINE-AUDIT.md](STRICT-GATE-OFFLINE-AUDIT.md)
supersedes prior verifier coverage statements: all 92 strict
workload/configuration cells, 8,556 medians and 59,892 inner samples
recomputed, 1,608 artifact hashes checked in total. Original strict
Magic/PEXT disabled PASS, enabled FAIL (3/9 adverse cells) reproduced
exactly, including original RNG and reported median rounding.
No new benchmark, threshold change, independent acceptance or
candidate change.
