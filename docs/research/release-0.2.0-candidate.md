# Provisional production candidate

Round 42 pair-all, 497/522 strict historical wins; 487 >=3%, 73 >=2x. Selected for final production validation after reviewing round 43 and replay results; no final shipping score is asserted.

Exact feature closure before source specialization:

`exp-align32,exp-blocked-sliders,exp-bool-attacks,exp-castle-delta,exp-checked-known,exp-checker-rays,exp-color-make,exp-compact-attacks,exp-compact-board,exp-copy-perft,exp-direct-legal,exp-early-san,exp-ep-candidates,exp-fen-rank,exp-full-visitor,exp-fused-geometry,exp-fused-perft,exp-hash-king-single,exp-hash-pawn-fixed,exp-hash-pawn-home,exp-hash-small-role,exp-hq-checkers,exp-inline-make,exp-known-role,exp-layout-roles,exp-leaf-base,exp-leaf-check-delta,exp-leaf-direct,exp-mutation,exp-no-danger-needed,exp-pair-move-store,exp-pair-pawn-store,exp-pawn-batch-count,exp-pawn-count-promo-gate,exp-pawn-count-union,exp-pawn-double-reuse,exp-perft-kernel,exp-perft-xor,exp-promotion-batch,exp-quiet-ep-gate,exp-quiet-fast,exp-raw-promotion-gate,exp-ray-prefilter,exp-refresh-inline,exp-role-kernel,exp-role-kernel-common,exp-san,exp-special-cold,exp-static-sliders,exp-static-unchecked,exp-uci,exp-uci-direct,exp-uci-sort-key,exp-undo-outside,exp-unmake-xor,exp-zone-knights,exp-zone-sliders`

Round 42 commit: 05fecd07; run: 46236626445. All 18 jobs passed. Raw results archived in benchmarks/competitive/results/optimization-bakeoff-20261126/round42-recovered. Source branches and feature-enabled workflows remain in Git history.


## Research closeout

| Round | Configuration | Strict wins | >=3% faster | >=2x faster |
|---|---|---:|---:|---:|
| 34 | Role-common HQ (historical peak) | 497/522 | 485 | — |
| 38 | Champion repeat | 487/522 | 473 | — |
| 38 | Quiet specialization | 494/522 | 487 | — |
| 41 | Quiet geometry | 493/522 | 480 | 70 |
| 42 | Paired target stores | 478/522 | 465 | 78 |
| 42 | Paired target + pawn stores | 497/522 | 487 | 73 |
| 42 | Paired stores + promotion | 488/522 | 483 | 76 |
| 43 | Pawn displacement hash | 498/522 | 490 | 85 |
| 43 | Knight displacement hash | 479/522 | 467 | 73 |
| 43 | Both displacement hashes | 487/522 | 475 | 68 |

Rounds 42 (05fecd07, run 46236626445), 43 (c04ebd4b, run
46237577894) and corrected replay (ee1803d7, run 46239561010) completed
successfully (18, 18 and 3 jobs). All raw TSVs recovered; round 42 used
the embedded log payload rather than authenticated ZIP downloads, and one
round 43 Windows artifact was recovered from the same embedded payload.
The original per-job metadata remains linked from the GitHub runs.

Round 42 pair-all is selected for production validation, **not** on the
basis of a one-case difference in score. It replicated the historical
497/522 peak without adding the round 43 displacement tables; pair-all
won 4/12 native trusted-replay cases (geomean fastest-peer ratio 0.732x).
The best pawn-only variant scored 498, but still lost 7/12 trusted
cases (0.757x geomean, worst 0.419x). Quiet and both-displacement
replay candidates did not remove the contract gap. A single extra
experiment batch is optional; we stop here because the remaining gap
is substantially explained by packed input and cache maintenance and
the proposed alternatives do not demonstrate repeatable full-contract
leadership. No prepared/compact/batch experimental API will ship.

The round 42/43 paired baseline was a research configuration (default
baseline-o), **not** shipped 0.1.11. The final validation workflow builds
the same harness against tag v0.1.11 and the production 0.2.0 candidate
with identical peer revisions/compiler/runner flags.

## Focused replay (historical diagnostics, ns/ply)

Medians of the two counterbalanced per-run median samples. Native
Shakmaty uses enriched Move metadata and does not maintain the same
Polyglot/checker caches. Matched-output lanes explicitly emit keys or
keys + checkers per ply; these are separate from the strict count.

| OS | Model | Corpus | Lane | Giga | Shakmaty | Giga speed ratio |
|---|---|---|---|---:|---:|---:|
| macos-15 | champion | seeded | replay_checked_native | 15.256 | 48.435 | 3.175x |
| macos-15 | champion | lichess300 | replay_checked_native | 24.359 | 58.294 | 2.393x |
| macos-15 | champion | seeded | replay_trusted_native | 7.624 | 6.434 | 0.844x |
| macos-15 | champion | lichess300 | replay_trusted_native | 15.232 | 8.151 | 0.535x |
| macos-15 | champion | seeded | replay_polyglot_each_ply | 6.122 | 32.897 | 5.373x |
| macos-15 | champion | lichess300 | replay_polyglot_each_ply | 11.439 | 45.414 | 3.970x |
| macos-15 | champion | seeded | replay_polyglot_and_checkers_each_ply | 7.452 | 35.334 | 4.741x |
| macos-15 | champion | lichess300 | replay_polyglot_and_checkers_each_ply | 14.996 | 47.301 | 3.154x |
| macos-15 | quiet | seeded | replay_checked_native | 16.207 | 48.448 | 2.989x |
| macos-15 | quiet | lichess300 | replay_checked_native | 24.987 | 57.157 | 2.287x |
| macos-15 | quiet | seeded | replay_trusted_native | 7.439 | 6.281 | 0.844x |
| macos-15 | quiet | lichess300 | replay_trusted_native | 15.174 | 7.929 | 0.523x |
| macos-15 | quiet | seeded | replay_polyglot_each_ply | 5.945 | 32.425 | 5.455x |
| macos-15 | quiet | lichess300 | replay_polyglot_each_ply | 11.626 | 45.854 | 3.944x |
| macos-15 | quiet | seeded | replay_polyglot_and_checkers_each_ply | 7.695 | 36.219 | 4.707x |
| macos-15 | quiet | lichess300 | replay_polyglot_and_checkers_each_ply | 15.305 | 47.583 | 3.109x |
| macos-15 | sparse | seeded | replay_checked_native | 16.103 | 48.813 | 3.031x |
| macos-15 | sparse | lichess300 | replay_checked_native | 25.110 | 61.371 | 2.444x |
| macos-15 | sparse | seeded | replay_trusted_native | 7.628 | 6.339 | 0.831x |
| macos-15 | sparse | lichess300 | replay_trusted_native | 15.646 | 8.318 | 0.532x |
| macos-15 | sparse | seeded | replay_polyglot_each_ply | 6.193 | 33.160 | 5.354x |
| macos-15 | sparse | lichess300 | replay_polyglot_each_ply | 12.006 | 45.759 | 3.811x |
| macos-15 | sparse | seeded | replay_polyglot_and_checkers_each_ply | 7.507 | 35.705 | 4.756x |
| macos-15 | sparse | lichess300 | replay_polyglot_and_checkers_each_ply | 15.370 | 48.099 | 3.129x |
| ubuntu-24.04 | champion | seeded | replay_checked_native | 10.605 | 34.309 | 3.235x |
| ubuntu-24.04 | champion | lichess300 | replay_checked_native | 20.898 | 41.719 | 1.996x |
| ubuntu-24.04 | champion | seeded | replay_trusted_native | 6.054 | 6.339 | 1.047x |
| ubuntu-24.04 | champion | lichess300 | replay_trusted_native | 14.941 | 6.708 | 0.449x |
| ubuntu-24.04 | champion | seeded | replay_polyglot_each_ply | 4.134 | 19.401 | 4.694x |
| ubuntu-24.04 | champion | lichess300 | replay_polyglot_each_ply | 10.341 | 34.317 | 3.319x |
| ubuntu-24.04 | champion | seeded | replay_polyglot_and_checkers_each_ply | 6.019 | 23.857 | 3.963x |
| ubuntu-24.04 | champion | lichess300 | replay_polyglot_and_checkers_each_ply | 15.238 | 36.970 | 2.426x |
| ubuntu-24.04 | quiet | seeded | replay_checked_native | 11.046 | 33.693 | 3.050x |
| ubuntu-24.04 | quiet | lichess300 | replay_checked_native | 21.422 | 42.968 | 2.006x |
| ubuntu-24.04 | quiet | seeded | replay_trusted_native | 5.887 | 6.310 | 1.072x |
| ubuntu-24.04 | quiet | lichess300 | replay_trusted_native | 15.242 | 6.891 | 0.452x |
| ubuntu-24.04 | quiet | seeded | replay_polyglot_each_ply | 4.048 | 19.519 | 4.821x |
| ubuntu-24.04 | quiet | lichess300 | replay_polyglot_each_ply | 10.723 | 35.136 | 3.277x |
| ubuntu-24.04 | quiet | seeded | replay_polyglot_and_checkers_each_ply | 6.166 | 23.945 | 3.883x |
| ubuntu-24.04 | quiet | lichess300 | replay_polyglot_and_checkers_each_ply | 15.227 | 37.336 | 2.452x |
| ubuntu-24.04 | sparse | seeded | replay_checked_native | 10.561 | 32.910 | 3.116x |
| ubuntu-24.04 | sparse | lichess300 | replay_checked_native | 20.111 | 41.845 | 2.081x |
| ubuntu-24.04 | sparse | seeded | replay_trusted_native | 6.308 | 6.367 | 1.009x |
| ubuntu-24.04 | sparse | lichess300 | replay_trusted_native | 14.608 | 7.335 | 0.502x |
| ubuntu-24.04 | sparse | seeded | replay_polyglot_each_ply | 4.405 | 19.178 | 4.354x |
| ubuntu-24.04 | sparse | lichess300 | replay_polyglot_each_ply | 10.781 | 34.877 | 3.235x |
| ubuntu-24.04 | sparse | seeded | replay_polyglot_and_checkers_each_ply | 6.426 | 23.159 | 3.604x |
| ubuntu-24.04 | sparse | lichess300 | replay_polyglot_and_checkers_each_ply | 15.367 | 36.958 | 2.405x |
| windows-2025 | champion | seeded | replay_checked_native | 16.558 | 43.835 | 2.647x |
| windows-2025 | champion | lichess300 | replay_checked_native | 26.766 | 55.894 | 2.088x |
| windows-2025 | champion | seeded | replay_trusted_native | 7.690 | 9.107 | 1.184x |
| windows-2025 | champion | lichess300 | replay_trusted_native | 9.212 | 9.156 | 0.994x |
| windows-2025 | champion | seeded | replay_polyglot_each_ply | 5.668 | 22.778 | 4.018x |
| windows-2025 | champion | lichess300 | replay_polyglot_each_ply | 6.390 | 36.865 | 5.769x |
| windows-2025 | champion | seeded | replay_polyglot_and_checkers_each_ply | 7.940 | 26.079 | 3.285x |
| windows-2025 | champion | lichess300 | replay_polyglot_and_checkers_each_ply | 9.814 | 40.851 | 4.163x |
| windows-2025 | quiet | seeded | replay_checked_native | 16.655 | 45.881 | 2.755x |
| windows-2025 | quiet | lichess300 | replay_checked_native | 26.758 | 57.285 | 2.141x |
| windows-2025 | quiet | seeded | replay_trusted_native | 7.769 | 9.109 | 1.173x |
| windows-2025 | quiet | lichess300 | replay_trusted_native | 8.406 | 9.137 | 1.087x |
| windows-2025 | quiet | seeded | replay_polyglot_each_ply | 5.707 | 23.273 | 4.078x |
| windows-2025 | quiet | lichess300 | replay_polyglot_each_ply | 6.819 | 36.533 | 5.357x |
| windows-2025 | quiet | seeded | replay_polyglot_and_checkers_each_ply | 7.754 | 26.058 | 3.360x |
| windows-2025 | quiet | lichess300 | replay_polyglot_and_checkers_each_ply | 8.725 | 40.499 | 4.642x |
| windows-2025 | sparse | seeded | replay_checked_native | 16.899 | 44.263 | 2.619x |
| windows-2025 | sparse | lichess300 | replay_checked_native | 26.696 | 56.128 | 2.102x |
| windows-2025 | sparse | seeded | replay_trusted_native | 8.081 | 9.102 | 1.126x |
| windows-2025 | sparse | lichess300 | replay_trusted_native | 8.685 | 9.142 | 1.053x |
| windows-2025 | sparse | seeded | replay_polyglot_each_ply | 5.843 | 22.668 | 3.879x |
| windows-2025 | sparse | lichess300 | replay_polyglot_each_ply | 6.679 | 36.636 | 5.485x |
| windows-2025 | sparse | seeded | replay_polyglot_and_checkers_each_ply | 8.221 | 26.102 | 3.175x |
| windows-2025 | sparse | lichess300 | replay_polyglot_and_checkers_each_ply | 9.381 | 40.841 | 4.354x |


Prepared metadata, compact replay and batch final-state diagnostics
are preserved in the replay-head-to-head raw results and per-OS
replay-summary.md files. Prepared inputs can be fast when preparation
is excluded, but included preparation costs 19.7–21.3 ns/ply on
the tested runners; native Shakmaty is ~7.7–9.6 ns/ply in that lane.
Compact prepared final-state conversion is promising, but wire input
and full-state replay remain distinct. These lanes are unshipped
research, not production claims.

## Deferred work

Chessie and Owlchess are deferred as additional peers: the pinned
six-library matrix is the bounded release scope, and no claims are made
about either additional library or their licensing. The JS browser UI
load test belongs to the separate JS repository and is not marked as
a completed Rust requirement.
