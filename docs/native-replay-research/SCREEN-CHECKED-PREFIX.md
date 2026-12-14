# Checked single-pass replay, public primitive regression and demand isolation

Disposition: HOLD publication. No downstream production modifications.

## Checked-prefix smoke promotion

Run 49314873854, workflow f3c20c8307cbe20f65d6badd030abc88908010d3,
library 2832fde9b2ee1fbe79014e60dda9765c57d36660. Smoke job passed
targeted exhaustive tests under Magic and PEXT, direct full intermediate
event/FEN/final refreshed Board96 parity and 30 paired blocks.

24,813 games and 1,648,660 source plies. Identical observation digest and
observed ply count across all arms for each mode. A/A2 checked separate
event+play_fast; B checked single-pass minimal; W warm preadmitted;
C cold full fast admission + minimal replay. C includes full-record
validation even on prefix workloads, so it performs additional work.
A/B preserve the same checked-prefix observation and validation scope
on the tested valid corpus. W uses earlier full checked admission.
All timers exclude corpus loading and benchmark parity setup.

| Mode | Observed plies | A ms | B ms | W ms | C ms | B/A paired [95% CI] |
|---|---:|---:|---:|---:|---:|---:|
| All positions | 1,648,660 | 60.627 | 43.064 | 22.975 | 68.266 | .70845 [.70647,.71044] |
| First bishop b5 and black queen | 1,428,621 | 51.238 | 36.315 | 19.793 | 64.012 | .70928 [.70630,.71411] |
| First rook capture | 1,097,791 | 40.825 | 30.909 | 15.195 | 60.305 | .75719 [.75445,.75863] |
| First 12 plies | 295,416 | 9.671 | 7.452 | 3.517 | 47.331 | .77042 [.76909,.77152] |

W/A ratios .37924, .38594, .37209, .36304. C/A ratios 1.12377,
1.24873, 1.47704, 4.90159. Warm and cold comparisons do not have
identical admission scope, and no actual ChessDB speedup or
production validation-equivalence is inferred. B improves the
checked-prefix reference by 23.0–29.2% paired. Early stop leaves an
unvalidated suffix; a later error can follow earlier successful
callbacks; staging, cancellation and full-record-validation policies
remain the caller's responsibility. Tests include explicit odd length,
stale start, null policy and invalid suffix handling. Rich 100K pending.

## External MSRV and existing primitive gate

Run 49315257727, workflow 674ed7886bb59f419d47105c37108cd696f58e9d,
candidate 2e19b9816aa1472db2dac6d5247176e6a34e24c7, published
baseline 76dab009047e4e852b204f230fa4eb25ac49e82c.
External Rust 1.88 consumer passed; serial normal dependency graph
contains no Rayon or crossbeam. Default/all-feature platform jobs
are outstanding. Paired Magic and PEXT both produced byte-identical
full witnesses, SHA256
6b8ae62bf4cc94d53e3bea7d1d0e667546fac8109a1a1793983fb5554057957d.
But strict existing no-regression gate failed in six cells:

| Backend | Workload | Paired B/A | 95% CI |
|---|---|---:|---:|
| Magic | perft | 1.00545 | [1.00325,1.00589] |
| PEXT | render-fen | 1.01547 | [1.01225,1.01846] |
| PEXT | attacker-enumeration-256 | 1.00320 | [1.00053,1.00465] |
| PEXT | xray-lines-256 | 1.00579 | [1.00076,1.01577] |
| PEXT | see-replay-captures | 1.00545 | [1.00233,1.00892] |
| PEXT | see-replay-threshold-ge-zero | 1.00960 | [1.00628,1.01804] |

A/A2 confidence intervals include 1 for these cells. No existing
public transition source was replaced, but the feature-enabled
candidate binaries differ in SHA256. No causal layout finding yet.
Retain all flags, A/A2 controls, raw gate data and failed logs.
Do not weaken the strict existing release gate.

New diagnostic workflow 21043533f50673f296e6188be3b8d92765a36542,
run 49316705365, compares A/A2 same published build, A3 independent
published rebuild, D candidate with research disabled, F with
research enabled. Full primitive signature parity, 30 blocks, exact
witness, ELF text hash, symbol size and compressed disassembly.
Separate Magic and PEXT. Diagnostic only; existing gate remains
authoritative.

## Demand-specific primitive ablations

New isolated research source 95598d18e62021b79d0e61716257e401dd393e68
on 2e19b981. Implementation 6e67b733335a7ccfb1633a180a40a43653a4c747.
Workflow 2c1dcf13853b784da6333b62efadced5d1e1f624, run 49316362449.
No changes to published layout or encoding.

- Alternative occupied-square role resolution derives the three bits
  of the existing role discriminant from mutually exclusive role
  bitboards. This is a branch-free *source* alternative; generated
  instructions and performance require assembly/timing evidence.
  No persistent role planes, no additional board state.
- Position-only replay contract includes ply zero and all observed
  post-move positions; allows early Break; caches remain stale after
  fast moves. Compare existing fast transition, minimal event kernel
  with unused event and bit-plane alternative. Compiler may eliminate
  unused event construction; no unverified performance claim.
- ValidatedReplayStart borrows exact coherent immutable Board and
  checks coherence once. Every record still undergoes fast checked
  full-stream admission; compare repeated start validation versus
  reuse. Both construct the same 24-byte token and use same vector
  allocation. Lifetimes constrain exact start and byte range; no
  durable storage identity or cross-snapshot trust is granted.

Targeted Magic/PEXT special-move and boundary tests; direct full
intermediate FEN/event/Board96 parity; identical observation hashes
and counts. 25K screen, four demand families (full event, full
position, first 12 plies with initial endpoint, admission); 30 paired
blocks and assembly. Results pending. No combined candidate
acceptance before independent evidence.

## Parallel research coordination

Observed ChessDB research/checked-event-consumer
51442a40d2a073b532d773ed7b6feaa5beed6981 and
research/post-move-event-execution a787abc990689ba27a9441c792927b0d2562933a.
Do not duplicate ChessDB query planner or consumer work. Supply
board primitives and exact semantic/validation requirements. PlyByte
agent retains sequential/sparse cursor production design.
Million-source isolated kernel run 49314541787 passed corpus/oracle
preparation and is measuring paired UCI/full-event scans; no final
result yet at this checkpoint.
