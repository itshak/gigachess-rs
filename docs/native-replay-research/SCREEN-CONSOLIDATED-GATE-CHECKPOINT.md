# Consolidated candidate: strict gate checkpoint and expanded variant oracle

Disposition: HOLD production release. Exact library candidate remains
471b176b758e68e63864be7d520d960a479e86ea. No library implementation
changes in this checkpoint.

## Strict public primitive gate (run 49324756414)

Published baseline 76dab009047e4e852b204f230fa4eb25ac49e82c.
Workflow bfce1364491c1cd4f70531d903603717ade8188b. Existing strict
30-block gate unmodified, complete correctness witness parity.
Both default (research-disabled) Magic and PEXT jobs PASS.
For each backend all three executable .text sections exactly match
published source. Independent A2 Magic trusted replay control
drifts 1.004952 [1.000278,1.014107]; candidate .997249
[.991872,1.007235]. Do not conflate same source, exact executable
text and statistical timing equivalence.

Both research-enabled gates FAIL, .text differs. All flags below
retained with raw paired rows, independent A/A2 controls and logs.

| Backend | Workload | B/A | 95% CI |
|---|---|---:|---:|
| Magic | movegen | 1.009118 | [1.002360,1.014331] |
| Magic | trusted-replay | 1.027127 | [1.019007,1.031662] |
| Magic | checked-replay | 1.021115 | [1.018828,1.024846] |
| PEXT | perft | 1.004739 | [1.003767,1.006481] |
| PEXT | see-square-ordinary | 1.005424 | [1.001878,1.007952] |
| PEXT | see-moves-ordinary | 1.004236 | [1.001386,1.004968] |
| PEXT | see-square-complex | 1.002222 | [1.001175,1.005440] |
| PEXT | see-moves-complex | 1.001523 | [1.000715,1.003471] |
| PEXT | see-square-promotion | 1.012987 | [1.011330,1.014483] |
| PEXT | see-moves-promotion | 1.017959 | [1.016082,1.021055] |
| PEXT | see-square-en-passant | 1.008531 | [1.006041,1.013721] |
| PEXT | see-moves-en-passant | 1.016748 | [1.015057,1.018887] |

No gate waiver. The experimental enabled configuration is essential
to the new replay API, so default-feature PASS does not justify
production adoption. External Rust 1.88 consumer and consolidated
Linux x86/ARM full correctness passed. Windows in progress,
macOS hosted runner queued at retrieval.

## Normalized assembly analysis

New diagnostic research/native-replay-layout/normalize.py processes
original archived objdump -Cd disassemblies from 49316705365 and
49319058831. Removes absolute function addresses by retaining
instruction offsets; normalizes direct symbolic jumps/calls and
symbol-resolved RIP-relative references. Does not remove arbitrary
immediates or all relocations; duplicate symbol names disambiguated
by observed ordinal. This is a conservative text comparison, not
a binary semantic equivalence proof or hardware profile.

Original Magic enabled: identical normalized blocks 447/455 board,
458/460 geometry, 483/488 witness. Original PEXT enabled:
454/459 board, 460/463 geometry, 475/490 witness. Independent A3
and disabled D blocks identical to A in all these binaries.
Board::to_fen and push_u16 retain 706 and 131 decoded instructions,
respectively, across all controls. Magic normalized functions
identical; PEXT normalized FEN blocks differ in feature-enabled F
and in the manifest-only empty-feature D. Therefore no proof that
all differences are mere relocations. The prior feature-only
timing control still establishes that source-algorithm changes
are not necessary for regressions. Raw diagnostic JSON retains
changed symbols, missing symbols, and focus comparisons. No
arbitrary layout tuning or acceptance threshold changes.

## Expanded independent variant correctness

Workflow source af6459f7e3b89b16eb5e28bd712b58f965d1a330,
run 49326332828. Python-chess 1.11.2 generates deterministic legal
multi-ply records from all 960 Chess960 start arrangements, standard
games, sparse castling starts in both colors, EP/promotion fixtures,
and legal analysis null moves. Independent FEN oracle after each
move compares occupancy/role/color, side, active castling rook
identity, raw EP and clocks. Variant identity explicit.
Compare certified role planes, checked chain, position-only
early stop, and both whole-record tails against checked reference
event and refreshed Board96. Real AtomicBool acquire/release poll
tests cancellation after observation stop; malformed suffix must
still fail. This is correctness coverage, not timed cancellation
cost. Same exact consolidated code, Magic and PEXT. Fixture
counts/hash and test logs are emitted by CI. No result asserted
before completion.

## Other work in progress

49324756391: 100K exact corpus reconstruction.
49324756406: million-source independent oracle stage passed;
paired performance and intermediate parity stage running.
49324926443: native million-game original extraction, independently
generated SAN PGN, and byte-identical Compact reimport check passed;
official SCID build/import running. Exact ordered UCI digest must
match in every scan before any performance claim.
Do not duplicate downstream ChessDB event-SPI qualification;
its separate branches exist, no production changes by this agent.
Remaining: exact combined results, enabled gate disposition,
independent review and coordinator decision. No publication.

## Subsequent completed results

Variant oracle 49326332828 PASSED Magic and PEXT on exact
471b176b758e68e63864be7d520d960a479e86ea. 1,136 games, 68,069
plies, all 960 initial arrangements, 112 sparse castling starts,
1,234 castles, 341 EP, 236 promotions, 2,902 nulls, 8,056 captures.
All lanes, malformed suffix and atomic cancellation parity passed.
Consolidated Windows full contract also passed.

Native million 49324926443 FAILED in the import-receipt assertion
after successful SCID build/import: FileNotFoundError for relative
evidence/scid-import.json because step cwd is the PlyByte checkout.
Actual archived receipt confirms 996,160 imported games,
14,218,926,862 ns import. Independent digest a41ba9da8fa643a1;
Compact exact reimport and original word SHA256 match
2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12.
No scan timing was reached. Correct receipt lookup to the workspace
absolute evidence path and rerun unchanged candidate, preserving
all earlier artifacts. Attempted correction blocked by execution
tool; not applied, no retry dispatched. Full failed logs and
receipts archived; not a measured engine regression.
