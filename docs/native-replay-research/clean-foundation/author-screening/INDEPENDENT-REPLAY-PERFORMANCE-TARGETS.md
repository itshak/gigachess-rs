# Independent replay performance targets

Source foundation C: 090da6ee8996f46b2850964a47636c47ce636fac.
This is a **preliminary numerical handoff, subject to reviewer screening**.
The tables below measure the preceding C revision before the removal
of two duplicate inline attributes. They do not claim final-C
qualification. Exact final-C extended comparisons remain pending.
B is an opaque, independently measured numerical reference, not an
implementation supplied to the author. D must match or exceed B on
equivalent work. No implementation-specific comparator materials are
included.

## Operation and input definitions

The companion implementation specification defines functional contracts.
The timing boundary for warm lanes starts after full admission.
Cold lanes include start validation, certificate preparation and
execution, excluding initial corpus file loading. The checked lanes
include validation at the specified scope. All arms use identical
logical sinks: every move-event field, or selected position
bitboards and ply; complete logical state and terminal Board96
are checked separately from timing. Early workloads observe at most
12 moves per game, with position ply 0 included. All whole-record
checked workloads validate the complete record; early full
observation stops callbacks only. Whole-record scans include polling.

Corpora:
- Rich variants: independent legal fixtures with all 960 starts,
  standard games, sparse Chess960 castle starts, promotions, EP
  and nulls; 1,136 games, 68,069 plies. Independent python-chess
  1.11.2 generator, seed 0x96020261214; start FEN and canonical
  word and post-state FEN per ply. Coordinator supplies approved
  input file or approved generator, not comparator-specific probe.
- 25K: approved realistic-25000 fixture, projection 24,813 nonempty
  standard mainlines, 1,648,660 plies. Common PGN SHA-256
  7c69e8e5f9fdcfecbdd1a205246aa20e312fd126488d2d1d97a25f948e614783.
- 100K: approved rich-100000 projection, 100,000 games, 6,717,385
  plies. Common PGN SHA-256
  e174c249258ad2966f2bd0cf91b90ff2b558d8a28f553f720b9acbe26fd96ec8.
- Million: approved realistic-1000000 projection, 996,160 nonempty
  standard mainlines and 66,636,922 plies. Canonical record file
  SHA-256 2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12.
  Binary projected records: u32 little-endian ply count followed by
  that many u16 little-endian canonical words. Coordinator supplies
  approved corpus custody; do not access unrestricted repos.

## Preliminary measurements

Ubuntu 24.04 x86-64; Rust 1.97.1 release build, default Magic,
30 randomized paired blocks after warmup. A/A2 independently
built published baseline, B numerical reference, C predecessor
foundation. Times are median milliseconds per complete corpus
operation, ratios are medians of paired ratios, not ratios of
medians. CI is paired bootstrap 95%. All timed output signatures
and counts matched; correctness parity was checked before timing.
A/A2 controls quantify noise. A preliminary adapter repeated
start validation on baseline shared-start modes, unlike B/C;
do not infer attributable C/A gains there. The final comparison
uses equivalent once-validated starts. Memory here is only token
size (24 bytes for shared-start tokens), not measured process RSS.
Final qualification adds process memory, word lanes, actual
cancellation and additional platforms.

Aspirational targets mean lower latency, i.e. 0.95, 0.90, 0.80
times B's median, not throughput multipliers. These are guidance;
future acceptance uses same-run paired D/B intervals, not absolute
times from different machines.

### Rich variants

| Operation ID | A | A2 | B / D match | C | C/B [95% CI] | D −5% | D −10% | D −20% |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| admit-reference | 2.8720 | 2.8864 | 2.8937 | 2.8733 | 0.9935 [0.9884, 0.9976] | 2.7490 | 2.6044 | 2.3150 |
| admit-fast | 2.1498 | 2.1544 | 2.1185 | 2.1089 | 0.9947 [0.9855, 1.0031] | 2.0126 | 1.9067 | 1.6948 |
| admit-shared | 2.1612 | 2.1706 | 2.0535 | 2.0479 | 0.9988 [0.9889, 1.0024] | 1.9509 | 1.8482 | 1.6428 |
| prepare | 2.1866 | 2.1872 | 2.0853 | 2.0788 | 0.9966 [0.9875, 1.0039] | 1.9810 | 1.8767 | 1.6682 |
| events | 1.9340 | 1.9440 | 0.9451 | 1.9113 | 2.0255 [2.0137, 2.0366] | 0.8978 | 0.8506 | 0.7561 |
| events-early | 0.3783 | 0.3747 | 0.2260 | 0.3830 | 1.6804 [1.6647, 1.7162] | 0.2147 | 0.2034 | 0.1808 |
| positions | 1.3570 | 1.3554 | 0.8558 | 1.3122 | 1.5362 [1.5202, 1.5449] | 0.8130 | 0.7703 | 0.6847 |
| positions-early | 0.2570 | 0.2550 | 0.2091 | 0.2486 | 1.1955 [1.1622, 1.2308] | 0.1986 | 0.1881 | 0.1672 |
| checked-prefix-early | 0.5571 | 0.5616 | 0.4751 | 0.5818 | 1.2280 [1.2087, 1.2514] | 0.4514 | 0.4276 | 0.3801 |
| checked-full | 2.8247 | 2.8246 | 2.2648 | 2.9408 | 1.3004 [1.2960, 1.3089] | 2.1515 | 2.0383 | 1.8118 |
| checked-full-early | 2.2813 | 2.2786 | 2.2401 | 2.4008 | 1.0697 [1.0621, 1.0801] | 2.1281 | 2.0161 | 1.7921 |
| cold-events | 4.1177 | 4.1281 | 3.0132 | 3.9983 | 1.3268 [1.3149, 1.3324] | 2.8625 | 2.7119 | 2.4105 |
| cold-events-early | 2.5589 | 2.5550 | 2.3007 | 2.4482 | 1.0604 [1.0522, 1.0692] | 2.1857 | 2.0707 | 1.8406 |
| cold-positions | 3.5357 | 3.5447 | 2.9577 | 3.3752 | 1.1478 [1.1427, 1.1551] | 2.8098 | 2.6620 | 2.3662 |

### 25K

| Operation ID | A | A2 | B / D match | C | C/B [95% CI] | D −5% | D −10% | D −20% |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| admit-reference | 64.1737 | 64.1776 | 64.2393 | 62.9210 | 0.9808 [0.9779, 0.9823] | 61.0274 | 57.8154 | 51.3915 |
| admit-fast | 46.8294 | 46.9551 | 46.2365 | 45.6823 | 0.9884 [0.9852, 0.9901] | 43.9247 | 41.6129 | 36.9892 |
| admit-shared | 46.8195 | 46.8792 | 44.3036 | 43.6874 | 0.9853 [0.9826, 0.9911] | 42.0884 | 39.8732 | 35.4429 |
| prepare | 46.7754 | 46.9520 | 44.3550 | 43.7145 | 0.9851 [0.9843, 0.9866] | 42.1373 | 39.9195 | 35.4840 |
| events | 45.8092 | 45.8318 | 22.1685 | 44.3903 | 2.0024 [2.0006, 2.0047] | 21.0601 | 19.9517 | 17.7348 |
| events-early | 7.1971 | 7.1904 | 4.4753 | 7.2925 | 1.6340 [1.6243, 1.6805] | 4.2516 | 4.0278 | 3.5803 |
| positions | 31.1639 | 31.1434 | 20.0549 | 30.1460 | 1.5019 [1.5006, 1.5042] | 19.0521 | 18.0494 | 16.0439 |
| positions-early | 4.7799 | 4.8627 | 3.9231 | 4.5866 | 1.1700 [1.1446, 1.1752] | 3.7269 | 3.5308 | 3.1385 |
| checked-prefix-early | 10.1145 | 10.1111 | 8.2742 | 10.6101 | 1.2811 [1.2787, 1.2851] | 7.8605 | 7.4468 | 6.6193 |
| checked-full | 62.2138 | 62.3789 | 49.7697 | 64.5074 | 1.2957 [1.2935, 1.2979] | 47.2812 | 44.7927 | 39.8158 |
| checked-full-early | 48.8512 | 48.8651 | 48.4730 | 51.4640 | 1.0591 [1.0582, 1.0629] | 46.0494 | 43.6257 | 38.7784 |
| cold-events | 92.6249 | 92.7308 | 66.5051 | 88.1481 | 1.3249 [1.3221, 1.3270] | 63.1798 | 59.8546 | 53.2041 |
| cold-events-early | 54.1058 | 54.1897 | 48.7500 | 51.1055 | 1.0480 [1.0443, 1.0512] | 46.3125 | 43.8750 | 39.0000 |
| cold-positions | 77.9671 | 78.2126 | 64.3789 | 73.9098 | 1.1470 [1.1460, 1.1492] | 61.1600 | 57.9410 | 51.5032 |

## Workload identifiers

- admit-reference: Full checked admission, per-record start check.
- admit-fast: Checked fast admission, per-record start check.
- admit-shared: Record admission with shared validated starts.
- prepare: Start validation and record admission.
- events: Warm byte move facts, complete.
- events-early: Warm byte move facts, stop at ply 12.
- positions: Warm byte positions, complete including ply 0.
- positions-early: Warm byte positions, stop at ply 12.
- checked-prefix-early: Checked prefix, stop at ply 12.
- checked-full: Complete checked scan, all move facts.
- checked-full-early: Complete validation, observe first 12 plies.
- cold-events: Start + admission + complete byte events.
- cold-events-early: Start + admission + first 12 byte events.
- cold-positions: Start + admission + complete positions.


## Priorities and acceptance

Warm complete move-fact replay currently takes approximately 2.0x
B's latency on both preliminary corpora; full position observation
approximately 1.5x; checked prefix/full observation approximately
1.23–1.30x. Those are the primary independent optimization gaps.
Admission and shared-start preparation already approximately match
B; preserve them rather than optimize noise. End-to-end gains are
smaller than isolated warm gains; measure them explicitly.

Final expanded word/byte, cache, cancellation, memory, ARM64,
100K, million and actual native-consumer rows are pending or
unavailable until equivalent qualification completes. No inferred
measurements or target times are substituted.

The operator must compare A/A2/B/C/D from exact source packages,
identical compiler/settings/corpus, same logical output, randomized
paired blocks and full raw retention. Require exact parity first.
A D/B interval entirely above 1 is adverse; entirely below 1 is
a measured win; crossing 1 is inconclusive, not demonstrated
superiority. Review A/A2 drift and relevant effect size; retain
all adverse results and do not weaken existing strict primitive
rules. Nonregression and publication approval remain independent
gates. Author receives only screened numerical feedback and logical
failures, never reference implementation-specific material.
