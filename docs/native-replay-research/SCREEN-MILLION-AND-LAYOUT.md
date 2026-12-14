# Million-record minimal replay, checked replay promotion, role-plane and layout evidence

Disposition: HOLD production publication. No production downstream changes.

## Isolated minimal replay at million scale

Run 49314541787, workflow 793d9093a6ebe20bc087f198055a92fc9281d0c5,
library 2e19b9816aa1472db2dac6d5247176e6a34e24c7. Completed successfully.
Exact original million source: 996,160 nonempty standard games, 3,840 empty
excluded, zero nonstandard/null exclusions; 66,636,922 plies.
Word stream SHA256 2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12.
Independent Shakmaty UCI digest a41ba9da8fa643a1; full-event digest
27a47ca262ae3c0d. Complete per-ply event/FEN and final refreshed Board96
parity in all processes; 30 paired blocks per sink.

| Mode | A separate ms | A2 ms | B fused ms | C minimal ms | C/A paired [CI] |
|---|---:|---:|---:|---:|---:|
| UCI | 2376.956 | 2377.163 | 1737.575 | 1480.336 | .622992 [.621693,.624186] |
| Full event | 2246.393 | 2239.600 | 1836.855 | 1369.541 | .609229 [.608809,.609784] |

Full-event paired reduction 39.1%, ~48.65M plies/s. UCI reduction 37.7%.
Full checked admission 5.87–5.99 s per process, full parity 134.9–136.0 s
per process; separate native verification 12.89 s, extraction total
13.53 s. No cold scan or million-scale native SCID timing equivalence claimed.

## Checked-prefix 100K

Run 49314873854 successful both tiers. Exact 2832fde9b2ee1fbe79014e60dda9765c57d36660.
100K, 6,717,385 plies; direct intermediate parity and equal observation
digest/observed ply counts across same-scope lanes. Magic/PEXT tests passed.
A separate checked, B single-pass checked, W warm certified, C cold full
admission+minimal replay.

| Mode | Observed plies | A ms | B ms | W ms | C ms | B/A paired [CI] |
|---|---:|---:|---:|---:|---:|---:|
| All positions | 6717385 | 200.882 | 141.429 | 82.450 | 246.440 | .706703 [.702041,.712999] |
| First matching position | 5676696 | 169.918 | 119.045 | 70.999 | 228.400 | .702774 [.698207,.705709] |
| First rook capture | 4331862 | 134.747 | 100.521 | 54.894 | 211.980 | .743926 [.736559,.749345] |
| First 12 plies | 1186705 | 31.818 | 22.997 | 12.105 | 169.905 | .724423 [.720900,.726162] |

25.6–29.7% reduction. Cold full certificate arm performs extra work on
prefix searches (whole-record validation); never substitute prefix-only
validation where full suffix validation is required. No actual complete
ChessDB query speedup claim. User-visible observation digests and timing
rows preserved. No changes to error, cancellation or storage contract.

## Demand-specific 25K screen

Run 49316362449 passed. Exact 95598d18e62021b79d0e61716257e401dd393e68.
All intermediate parity and exact counts, 30 paired blocks. Full event
and position-only sink parity; initial position included in position lane.

| Mode | A ms | B ms | C ms | best paired [CI] |
|---|---:|---:|---:|---:|
| Full events (chain vs planes) | 25.924 | 20.545 | — | .792512 [.791094,.793298] |
| Full positions (reference vs minimal chain vs planes) | 29.490 | 24.455 | 20.274 | .687634 [.685893,.690120] |
| Early positions | 4.513 | 3.788 | 3.623 | .814782 [.796638,.827431] |
| Fast admission (repeated vs one-time validated start) | 45.841 | 44.834 | — | .976507 [.970427,.984372] |

Event result 20.7% lower latency beyond the isolated minimal chain.
Position result 31.2% vs existing fast transition, not a pure role
ablation; compare B and C for incremental contribution. Admission
reduction 2.35%, A2 drift 0.93%; retain controls, promote before accepting.
No persistent extra state, same mutually exclusive role planes, explicit
piece occupancy checks on untrusted path. No new stable API.

## Public primitive layout attribution

Run 49316705365 successful diagnostic, source 21043533f50673f296e6188be3b8d92765a36542.
A/A2 same published build, A3 independent published rebuild, D research
disabled, F research enabled. For all three binaries on both Magic and
PEXT, the .text SHA256 of A, A3 and D are exactly equal. F differs.
All correctness witnesses and per-workload signatures are equal.
This establishes unchanged default executable text in tested builds,
not universal timing equivalence or enabled-feature neutrality.

Independent published rebuild A3, despite identical text, shows e.g.
Magic trusted replay 1.02143 [1.00881,1.02641] and checked replay
1.00743 [1.00080,1.01607]. D has some timing flags with identical text.
F reproduces PEXT render-fen 1.01516 [1.01203,1.01856] and
threshold SEE 1.01026 [1.00277,1.01971] (A2 itself drifts in latter).
F newly flags Magic checked replay 1.02810 [1.01609,1.03536].
The first Magic perft regression did not reproduce. Do not discard
previous flags or declare that all are noise. PEXT Board::to_fen
symbol size stays 2848 bytes but address changes from decimal 2037696 to
2058192; helper size also unchanged.
Address/layout changes are observed; causality is not yet established.
Full raw rows, symbol tables and text hashes retained; compressed
assembly in original artifact/server with digest.

Original regression run 49315257727 completed FAILURE. MSRV, Linux
x86/ARM and Windows contract jobs passed; macos-26 cancelled before
executing, no macOS acceptance claim. Both strict paired jobs failed.
No threshold relaxation, no substitution of diagnostic for original gate.

## New bounded experiments

- 100K demand promotion 49318755411 and native SCID role-plane comparison
  49318755421, workflow source fdb2c2d1c37d5e4fc4a85dcfc4228ce4b79b285d.
  Exact 95598d18 library. Native A/A2 chain cursor vs B planes cursor,
  same compact certificate, one-time validated start fast checked
  admission measured separately; C point chain, P prepared planes,
  SCID native. 25K/100K matched corpus, direct event/FEN/Board96 parity.
  No unqualified result or change to downstream production.
- Checked bit-plane ablation 9489372a29a098a469a408e0d971926995846075
  on 2832fde9, source e855281098b400dad79a6a30c5970818af97a4a7,
  run 49319058702. Compare A/A2 checked chain, B checked planes,
  R separate checked reference. Exhaustive one-word and prefix errors,
  ordinary pre-mutation pseudo-legal/king safety retained, special
  fallback. No bypass of occupancy, legality or null policy.
- Empty-feature layout control 49319058831 at same workflow source:
  published baseline plus manifest-only replay-research feature,
  enabled with exact same feature name as F, versus A/A2/A3 published
  and F isolated candidate enabled. Distinguish feature identity from
  implementation additions. No release gate waiver.
- Hosted macOS retry 49319058652 on macos-15, exact isolated candidate.
  Not owner's Mac. No publish authorization.

Remaining: recover new experiments; select minimal proven combined
candidate, strict enabled-configuration public primitive gate,
downstream actual query qualification, independent review. No
universal cold or warm query leadership claim.
