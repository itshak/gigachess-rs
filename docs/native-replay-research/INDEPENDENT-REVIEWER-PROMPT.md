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
