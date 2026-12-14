# Native role-plane superiority, checked-plane rejection and feature control

Disposition: HOLD production publication. No production downstream changes.

## Native role-plane 25K

Run 49318755421, source fdb2c2d1c37d5e4fc4a85dcfc4228ce4b79b285d,
library 95598d18e62021b79d0e61716257e401dd393e68. Successful smoke job.
Exact previous standard mainline projection: 24,813 games, 1,648,660
plies, digest 4ae8c796c4800468; official SCID comparator pinned at
4a0d935680980ef135db089d7292bac18f76b1ca. Temporary native visitor,
same compact shared-start certificate, matched snapshot/record/byte
identity, full event/FEN/final refreshed Board96 parity for candidate.
Thirty paired blocks, ordered UCI sink; admission and verification
separate, not timed as native scan. No production adapter edits.

| Mode | Median ms | Ratio to A | Ratio to SCID [CI] |
|---|---:|---:|---:|
| A cursor chain | 30.782 | 1 | .995885 [.992477,.998190] |
| A2 cursor chain | 30.823 | 1.004216 | .995806 [.994127,1.000701] |
| B cursor planes | 24.959 | .812135 | .806935 [.805803,.808594] |
| C point chain | 37.014 | 1.204982 | 1.198207 [1.195468,1.201292] |
| P prepared planes | 23.192 | .754279 | .750066 [.748509,.752873] |
| Official SCID GameView | 30.917 | 1.004132 | 1 |

B/A .812135 [.808979,.815181] = 18.8% paired reduction vs chain cursor.
B/SCID .806935 = 19.3% lower warm native scan latency, ~1.239x
throughput. This is actual sequential native retrieval, not prepared
view. P excludes retrieval and is only diagnostic. A setup verification
296.66ms; point setup 17.31ms; cursor setup 2.20ms; full fast checked
shared certificate creation 66.13ms; parity 832.08ms. These are separate
single setup measurements, not paired causal estimates. Token 24B.
No cold validation-equivalence or complete-query leadership claim;
100K promotion still running at this checkpoint.

## Checked-plane ablation: REJECT performance adoption

Run 49319058702, exact 9489372a29a098a469a408e0d971926995846075,
passed exhaustive Magic/PEXT tests and direct intermediate parity.
Same 25K observations and counts. A/A2 checked single-pass chain,
B checked single-pass planes, R existing separate event+play_fast.
A/B equal checked-prefix validation scope. Thirty paired blocks.

| Mode | A ms | B ms | R ms | B/A paired [CI] |
|---|---:|---:|---:|---:|
| All positions | 54.126 | 58.277 | 74.659 | 1.075939 [1.068257,1.078410] |
| First matching position | 47.916 | 49.449 | 65.204 | 1.029199 [1.025694,1.034649] |
| First rook capture | 39.605 | 42.118 | 49.967 | 1.065895 [1.061501,1.070295] |
| First 12 plies | 9.336 | 9.902 | 12.088 | 1.057463 [1.050695,1.065870] |

All B cells adverse, +2.9–7.6%; no further promotion of this checked
variant. Retain 2832fde9b2ee1fbe79014e60dda9765c57d36660 checked
chain as qualified research lane. Do not infer that a certified
optimization is automatically appropriate for checked validation.

## Empty-feature control and executable layout

Run 49319058831 successful diagnostic both backends. A/A2 same
published build; A3 independent published build; D exact published
Rust source with a single manifest-only replay-research feature
enabled; F original isolated 2e19b981 feature enabled. Full signatures
and witnesses exact. A and A3 text hashes equal; D text differs from
A for all PEXT binaries and two of three Magic binaries (Magic
geometry text identical); F text differs across both backends.

PEXT render-fen A3/A .99975 [.99789,1.00323], D/A 1.02798
[1.02566,1.03310], F/A 1.03090 [1.02894,1.03442].
PEXT perft D/A 1.02594 [1.02187,1.02883], F/A 1.00166
[.99855,1.00313]. Magic render-fen D/A .99229 [.98887,.99454],
F/A .98777 [.98178,.99420]. Feature-only identity can materially
change layout and timing without changing source algorithms.
Effects vary across backend/workload; does not prove every candidate
regression is feature-only. Original strict gate remains failed.

Further symbol-table analysis of 49316705365: all common function/data
symbols carrying sizes have identical sizes between A and F.
Magic board 474/474 common, 439 relocated; geometry 485/485, 2
relocated; witness 497/497, 441 relocated. PEXT board 481/481 common,
83 relocated; geometry 491/491, 91 relocated; witness 503/503 common,
118 relocated, one A-only symbol. This is symbol evidence, not
instruction equivalence or isolated causal proof. Full raw symbol
tables and compressed assembly archived with hashes.

Featureless isolation experiment 4d977b586a0ae35066f865f394aa6e1e2417e912:
remove only experimental feature gates/manifest feature from
2e19b981, expose additive module as doc-hidden research-only in
disposable branch; Cargo.toml exact published baseline. Do not
publish or approve API. Workflow 7c80d2ef9180466d0df16108aadf539ea2fa7ba0,
run 49320748915, exact full witness, executable text hashes,
targeted tests, unchanged strict 30-block gate in Magic/PEXT.
If successful, coordinator must decide whether featureless additive
API is acceptable; no automatic release. No random feature-name tuning.

## Full-record validation with observation stop

New separate research source 1e7ecd82eb6616a7125fadcefab69d100fcd1785
based on qualified checked chain 2832fde9; no checked-plane adoption.
API replay_checked_observe_full has fallible callback and poll;
Flow::Break stops observation only, not validation. Validate suffix
using either existing checked play_fast with explicit king-capture
rejection or checked minimal transition with unused event discarded.
No callback or observer-state test in tail. Returns terminal board,
observed and validated plies; stale caches remain explicit. Input
error distinct from consumer/cancel; poll before each move and once
after last, including empty record. Initial framing/start errors
precede poll. Callback output provisional until success. No new
certificate and no change to variation/annotation semantics.
This is one possible explicit error/cancel contract, not approved
driver semantics. If driver already requires different error order,
retain its existing walker or adapt after separate parity proof.

Tests: full legal suffix, invalid word/null after Break, cancel in
tail, callback error, odd length and empty cancellation; exhaustive
65536 encoded suffix words after legal null in three starts under
both tails. Workflow 0943fde93a993a12dadfdd59c84ff64cc35b0a52,
run 49320230333. 25K paired A/A2 existing checked observer with
full suffix, B new checked tail, C minimal tail; no admission cache,
same observation digest and counts, all plies validated, terminal
refreshed Board96 parity. Four workloads; no speed result yet.
No reuse of prefix-only timing as full validation evidence.
