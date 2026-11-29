# Design — Rust reference and portable Board96

Read ADR-007 and v0.2.0 acceptance; pin released commit e95637db and
existing golden fixtures. Preserve shipped repr(C), align(32), Copy
Board (96B); use core::mem size_of/align_of/offset_of assertions on
supported targets. Do not use padding as wire bytes. Board96 v1
uses the shared-native-board spec byte offsets, canonical absent rights,
explicit LE fields and reserved zeros. Safe explicit byte read/write,
no unsafe transmute, unchecked enum creation or unaligned load.
Expose caller-owned buffer operations and ergonomic owned snapshot;
select names after microbenchmarks. Checked decode validates shape,
mask partition/kings, flags, rights, EP, clocks and recomputed hash/
checkers before constructing/publishing state. Define accepted playable
states consistently with JS, editor/setup separate; no silent narrowing
or overflow. Trusted path only for previously verified bytes, still
memory-safe, and documented. Rust native cache shortcuts remain explicit;
fully cached Board96 must not serialize stale checkers. No repeated FEN
parse to build native state.

Golden vectors include byte-level starting position, all special moves,
960 castling, clocks, EP, null, repetition, malformed data, reserved bytes,
offset/endian and per-ply Rust↔JS exchange. Generate in each language
independently and compare fixture SHA; run all 960 and deep perft.
Compare encode/decode vs FEN, native mutation/undo/copy/movegen and
replay vs published 0.2.0; require no material native regression.
Run cargo fmt/check/clippy/test, pinned release contract, existing
multi-platform CI and peer/performance gates. Use native Rust benchmarking
without adapter/codec overhead unless measuring that boundary.
Test real CBVault and BlindBase current lockfiles, update to candidate
crate, remove duplicate runtime board/state conversions; keep compressed
DB formats and test old content. CBVault open-source CI, BlindBase private
aiserver only (bounded job disk). Coordinate actual app release versions;
migration notes cover changed API and versioned binary contract.
No publish or tag until both sides agree and exact-source gates pass.
