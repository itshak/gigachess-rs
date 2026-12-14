# Strict primitive gate: complete offline evidence audit

Exact candidate 471b176b758e68e63864be7d520d960a479e86ea.
Published control 76dab009047e4e852b204f230fa4eb25ac49e82c.
Original workflow bfce1364491c1cd4f70531d903603717ade8188b,
run 49324756414. No new benchmark or candidate change.

The final acceptance verifier now reproduces the original strict
gate from every archived TSV, not only its JSON report. It checks
all seven inner samples, printed medians, checksum signatures,
30 timed block orders and warmup, the exact shared RNG consumption
order, and original 3000-resample bootstrap calculation. Geometry
medians are printed to two decimal places by the original Rust
example; the verifier first checks that formatting against the
seven samples, then uses the printed median exactly as the original
gate did. The initial offline audit exposed this expected rounding;
no sample or threshold was modified. All 92 workload/configuration
cells (276 arm/cells), 8,556 raw medians including warmup, and
associated 59,892 inner samples verified. Reproduced every reported
ratio, interval, flag, inconclusive cell and A/A2 drift; matching
full correctness witnesses and exact source receipts. The artifact
manifest checks now include the strict-gate files: 1,608 total
verified files across the acceptance verifier's covered manifests.

| Configuration | Strict flags | A/A2 drift cells | Reproduced disposition |
|---|---:|---:|---|
| Magic disabled | 0 | 1 | PASS |
| Magic enabled | 3 | 0 | FAIL |
| PEXT disabled | 0 | 2 | PASS |
| PEXT enabled | 9 | 0 | FAIL |

Enabled A/A2 intervals included parity in all cells. This is
not a basis for dismissing the twelve enabled adverse cells as
measurement noise. Existing code-layout diagnostics remain relevant,
but do not clear this gate or establish hardware-level causation.
The disabled PASS denotes no adverse cell under the original
statistical rule, not proof of precise timing equivalence.

Run:
`python3 research/native-replay-acceptance/verify.py docs/native-replay-research/evidence`

Output: evidence/acceptance-recomputed.json. This is a same-agent
offline audit, not independent review or a fresh CI run. It supersedes
earlier descriptions that strict reports were preserved but not
recalculated. The final engineering disposition and both downstream
handoffs remain unchanged. Await authorized independent/coordinator
decision on enabled regression and exact-source clean-room admissibility;
no speculative source edits, release or dependency promotion.
