# Shared native Board96 v1 — Rust peer of JS 0.7.0

## Why
The released 96-byte Rust v0.2.0 Board is the common reference for the
next native JS Board. Equal byte count is not binary compatibility.
ADR-007 mandates native-first performance and explicit versioning.
We need a safe portable codec and synchronized metadata semantics, not
a gratuitous new Rust board or another legacy runtime representation.

## What changes
- Assert released Board size/alignment/offsets; define Board96 v1 together
  with JS `compact-core-rust-parity-v0.7.0`.
- Implement explicit LE encode/decode and caller-owned buffer APIs;
  checked validation and cache parity, canonical reserved bytes/absent
  rights, safe owned trusted path where justified. No raw transmute.
- Agree empty/editor, clock bounds/overflow, colors and cache initialization.
  Preserve moves2, Polyglot, Chess960 and legal repetition.
- Keep native Rust Copy Board and hot operations unburdened by codecs or
  compatibility façades. Benchmark direct conversion separately.
- Coordinate actual dependency migrations for CBVault and BlindBase Rust,
  including direct decoding of compact stored position formats. Preserve
  stored data, validate existing databases, no forced 96B disk records.
- Native API changes permitted pre-1.0; use 0.2.1 for the next public
  minor if codec APIs ship, with changelog/migration. No release now.

## Impact
New shared binary format (version external to payload), additive or
justified breaking native API changes, no mandatory WASM or JS dependency.
JS proposal is the coordinated implementation counterpart. Preserve
existing Rust peer benchmark scope and separate private perft workspaces.
