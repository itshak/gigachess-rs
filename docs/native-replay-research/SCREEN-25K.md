# Completed 25K measurements and next qualification gates

## Transition screen — 49241574928 (success)
Exact corpus 24,813 games, 1,648,660 plies. Event digest 4ae8c796c4800468;
word digest ad6bb921a2c2fb41. Both Magic and PEXT correctness passed.
All modes use 30 deterministically shuffled paired blocks. Full output and
raw samples are preserved in evidence/49241574928. Ratios below are candidate/A;
less than 1 is faster. CI is percentile bootstrap of paired median ratios.

| Mode | A ms | A2 ratio | B1 ratio [CI] | B2 ratio [CI] | B3 ratio [CI] |
|---|---:|---:|---:|---:|---:|
| raw | 4.424 | 0.99982 | 1.00059 [0.99902, 1.00138] | 0.99980 [0.99826, 1.00179] | 1.00117 [0.99844, 1.00209] |
| checked-fast | 57.732 | 0.99667 | 1.00038 [0.99632, 1.00338] | 0.90952 [0.90608, 0.91412] | 0.83977 [0.83838, 0.84214] |
| checked-full | 64.106 | 1.00088 | 1.00847 [1.00266, 1.01292] | 1.01480 [1.00866, 1.02109] | 1.01060 [1.00217, 1.01786] |
| trusted-fast | 32.589 | 1.00472 | 1.00576 [1.00261, 1.00800] | 0.98006 [0.97863, 0.98133] | 0.94898 [0.94671, 0.94991] |
| trusted-full | 43.229 | 0.99908 | 0.99873 [0.99709, 0.99905] | 0.98043 [0.97879, 0.98163] | 0.99843 [0.99731, 1.00012] |
| trusted-hashed | 34.453 | 1.00136 | 1.00097 [0.99938, 1.00296] | 1.00827 [1.00704, 1.01101] | 1.00081 [0.99982, 1.00180] |
| trusted-checkered | 40.830 | 0.99850 | 0.99918 [0.99763, 1.00065] | 0.99554 [0.99417, 0.99685] | 0.99810 [0.99630, 1.00005] |
| validate-fast | 54.674 | 0.99965 | 1.00208 [0.99851, 1.00551] | 1.00428 [1.00256, 1.00972] | 1.01335 [1.00874, 1.01640] |
| checked-fast-event | 85.068 | 1.00117 | 0.98420 [0.98005, 0.98802] | 0.90208 [0.89616, 0.90614] | 0.90512 [0.90244, 0.90816] |
| checked-full-event | 93.089 | 0.99918 | 0.99787 [0.99321, 1.00068] | 1.01150 [1.00575, 1.01805] | 1.02408 [1.01930, 1.02875] |
| trusted-fast-event | 59.606 | 1.00027 | 0.97019 [0.96887, 0.97217] | 1.00626 [1.00451, 1.00771] | 0.99061 [0.98881, 0.99233] |
| trusted-full-event | 68.538 | 1.00005 | 0.98495 [0.98314, 0.98759] | 0.96996 [0.96826, 0.97242] | 0.97523 [0.97379, 0.97731] |

B1: retain for event-specific investigation; not universally beneficial.
B2: retain for fast-lane investigation; two hypotheses remain bundled.
B3: retain as research, not unconditional adoption; checked full event
regression about 2.4% and trusted event less improved than B1.
Raw sink and replay sink are not interchangeable; the raw mode also omits
board initialization. Checked versus trusted measures entire paths.
Baseline trusted word fast/hashed/checkered/full: 32.589/34.453/40.830/43.229 ms.
These are different kernel bodies, not isolated causal costs for cache updates.

Assembly: Move::from_word is a transparent wrapper with no separate call in
the captured loops. Checked full and MoveEvent have out-of-line calls in
the relevant baseline modes. Fast checked and trusted loops are inlined;
the ordinary transition increases static instruction footprint, despite
lower measured latency. Static instruction counts are not dynamic counts.
No proven isolated Undo saving. Hosted runner denied perf events
(perf_event_paranoid=4); no cycle/branch/cache-miss claim.
See assembly-summary.txt and original compressed artifact.

## Certified fused observation — 49242662765 (success)

Exact candidate 536bdddb47558e2ac2fee56ab274b8113853276c; feature
replay-research; independent branch research/native-replay-demand-output.
Same corpus, UCI sink, A/A2 and 30 paired blocks. Both targeted correctness
backends passed; every intermediate event and FEN compared to checked replay,
final caches refreshed then Board96 compared. Separate certificate cost
104.9–108.6 ms across processes (not included in replay).
Reference median 43.388 ms, fused 30.702 ms, narrow projection 31.355 ms.
Fused paired ratio 0.707629 [0.704928, 0.709476], narrow
0.722226 [0.720418, 0.724427]. Fused p95 30.981 ms.
Lead candidate fused, projection alternative retained but slower in this
workload. In-memory experiment, not direct SCID performance parity.
The observer sees post-move state; hash/checkers stale until refreshed.
Do not pass that board to full-cache consumers. Certification validates
exact copied start and immutably borrowed words, with explicit null policy.
Storage-level record/snapshot binding and checked fallback remain required.

## Official SCID specialized replay architecture

Inspected public src/gameview.h at 4a0d935680980ef135db089d7292bac18f76b1ca
for algorithmic understanding. It uses a compact piece-index representation,
direct lookup of mover/source, square-index lookup and material bookkeeping,
fused transition facts and side-specialized execution. It does not perform
the same checked full-board transition on every move. Do not copy GPL
implementation or transfer material to ScidVault's clean-room workspace.
The encoding supplies piece identity while moves2 encodes squares; our
measured fused event optimization eliminates avoidable repeated lookup
without altering moves2 or Board96. Remaining differences in storage,
state maintenance, validation, board lookup, and compiler behavior are not
quantitatively isolated. No structural-impossibility claim.

## Shared reachability

Independent branch research/native-replay-reachability.
Implementation 552d3b35fd68c96c299b603318336bef2da4e259,
qualification 1a65d47740e5eb60fa82d1606f62a0edfc7921c1.
Run 49243111569: both correctness backends passed.
Strengthens existing ReachSignature by summing positive role deficits:
one excess pawn supplies at most one promotion. Adds conservative
castling_rights_unreachable_from, requiring target rights to be a subset
of current rights and matching surviving Chess960 rook origins; different
variants yield no proof. No board layout change. Candidate additive API,
not stable or performance-qualified. ChessDB owns branch/scope/query policy.
Use existing MoveEvent for irreversible pawn/capture/promotion indicators;
rights changes can be derived from before/after rights. No competing state
representation. No production downstream repositories modified.

## In-progress gates

- 100K promotion, run 49244043781, source 189a307973fedfed0b964e4847a87725b67fa297.
  Reconstruct exact previous 100K source; verify digest; repeat 30 paired
  blocks of all transition event/word primary modes and fused/projection.
- Same-host native comparison, run 49244315361, source
  9547d55de2be956c2631f597ff026b5a714e22b3. Temporary CI checkout of
  pinned PlyByte, no downstream repository changes. Compare official
  SCID5 GameView, direct trusted native scan, reference and fused
  certificate-based scans. Record snapshot verification + copy + certificate
  separately; timed reference/fused verify exact current record words against
  certified owned copies, start and snapshot. This conservative identity
  check is not a zero-copy production admission design.
- 1M promotion remains gated on 100K results; no qualification claimed.
- Isolated Undo, board copy, EP/rights, per-move cancellation/callback,
  individual geometry and king-safety attribution, incremental hash
  alternatives and downstream regression testing remain open.
- Independent acceptance remains HOLD, no publication.
