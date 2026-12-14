# GigaChess native replay independent reviewer — pending complete qualification

Do not issue a final ACCEPT for the initial checkpoint alone.

Read README.md and all authoritative PlyByte OpenSpec documents at
f8984398fc78f1a658f95dd29f99bf8b50130d6d. Work on aiserver as debian.
Use GitHub Actions for substantial tests. No owner Mac development.
No GPL code transfer; no ScidVault clean-room access.

Verify published source 76dab009047e4e852b204f230fa4eb25ac49e82c and registry
checksum against archive and index; verify exact B1/B2/B3 and any subsequent
candidate revisions. Verify preserved original artifact SHA256SUMS against
PlyByte run 49236855636. Independently inspect run 49241574928 and subsequent
promoted runs, exact source and binary receipts, corpus digest, matched sinks,
A/A2 controls, raw samples, paired confidence intervals and rejected arms.
Check that timers exclude validation only when labeled trusted, and that
trusted fixture certification and parity are measured separately.

Review actual production diff for Board96/encoding/API stability; checked
error atomicity; promotions, null, Chess960 overlap, EP, rights, counters,
full-state hashes/checkers, undo and independent oracles. Require evidence
for every claimed causal cost, explicit unsupported counters, no silent
semantic changes or regressions across SEE, attack geometry and movegen.
Review proposed trust admission, exact start/snapshot/record binding and
fallback; no untrusted production bypass.

Require real 25K/100K/1M qualification and equivalent SCID comparison,
platform/MSRV/consumer evidence and quantitative remaining-gap explanation.
Report ACCEPT/HOLD/REJECT separately for each optimization and the proposed
integrated revision, with exact immutable revisions and evidence links.
Do not publish a crate or modify production consumer repositories.


## Current exact review candidate (not yet qualified)

Research consolidated 471b176b758e68e63864be7d520d960a479e86ea
on published 76dab009. Read all SCREEN-* checkpoints and latest
SCREEN-NATIVE-100K-CONSOLIDATION.md first. Independently verify
49324756391, 49324756406, 49324756414 and 49324926443, their raw
artifacts and exact source identities; do not treat queued/running
jobs as success. Preserve featureless failure 49320748915, original
regression 49315257727, feature/independent-build controls and
rejected checked role-plane 49319058702. Review composition
specifically: checked known mover uses chain capture lookup,
certified planes retain exact immutable admission, observer tail
validates every remaining word with fallible poll and staged
results. Verify no altered prior public transition source.
Separate warm native, cold checked-prefix, whole-record checked
and full-state APIs, including initial endpoint and cache contracts.
No approval of production feature/API until owner decision and
actual consumer integration. Report macOS only if a job executes
successfully; prior two jobs cancelled before start. Independent
ACCEPT requires resolved strict gate or explicit owner disposition
of independently reviewed evidence; reviewer must not silently
relax it. No publication.

## Current convergence checkpoint (supersedes stale pending statuses above)

Read [ACCEPTANCE-CHECKPOINT.md](ACCEPTANCE-CHECKPOINT.md) first.
Cross-platform correctness is now complete, including hosted macOS ARM
49361634881. Exact consolidated attribution 49361634912 completed,
enabled timing gate remains HOLD. Two bounded retries 49364172431
(native million) and 49363950730 (corrected cancellable admission)
not yet completed at checkpoint. No production pin promotion;
actual current ChessDB consumer evidence favors published dependency.
Verify same-agent raw evidence recalculation separately; no independent
ACCEPT has been issued.


## Final bounded engineering checkpoint

Read [ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md](ISSUE-48-FINAL-ENGINEERING-DISPOSITION.md)
for the latest authoritative statuses. Native million run 49364172431
SUCCESS: 996,160 games, 66,636,922 plies, exact digest a41ba9da8fa643a1,
paired B/SCID .936317 [.935270,.938119], 6.37% lower latency.
Cancellable admission and macOS ARM completed. All bounded retries
closed. Strict enabled gate remains HOLD; no waiver. Preserve
released 0.5.1 for current production, research pin 471b176b,
separate optional 2b250ba6. No independent acceptance or publication.
