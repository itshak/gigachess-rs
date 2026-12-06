# Final native foundation qualification receipt

Product: 0a4f6a461cea802c2d94444778c90dada3414506.
Baseline: fdd65da2f44cd65798faf22341f8a1ae47d26976.
Prior geometry/SEE-only candidate: 8ff8e36cc9e3995f1bc9e9428cf3b0a98b28321c.
Release staging (no publish): ad4d70bff2353e1bcab69f8e34681b4986f2a7ba.

This branch contains evidence and supplemental test programs only; it is
not a downstream dependency pin.

## Proven correctness
- Previous 8ff8e36c: all six public platforms passed 47655287097.
- Previous focused geometry/SEE control: 47667409572, four jobs passed,
  1536 positions, 4096 line pairs, 196608 line relations, 98304 legal capture
  queries; zero warmed allocations.
- Final Rust candidate: 11 local targeted suites passed, 2171 legal capture
  SEE comparisons, 28447 legal move-event transitions.
- Additional local exhaustive probe: 112 custom castling king/rook endpoint
  pairs (all distinct files on each side), 1048576 packed-word checks
  (eight positions, both checked modes, all 65536 words).
- Native move-event pseudo_legal follows Board::is_pseudo_legal, the scalar
  structural predicate. Existing pseudo_legal_moves generation already
  checks en passant king safety (and castling path safety). The independent
  packed-word oracle restores structurally valid EP candidates by coordinates.
  Pinned EP is accepted by the scalar event mode but refused by legal mode.
  Null is a structurally well-formed analysis pass, not an ordinary move.
- Final source's full public suite: 47668079539.
- Final 0.4.0 no-publish package preflight: 47668657036 passed, including
  new variant/events, Board96, null moves and external consumer.
- JavaScript explicit variant parity acce4f3f0c7c98e5412bad619a40a480a0a701b7:
  47668364823 passed on Node 22 and 24.
- Swift explicit variant parity 3bff5d2cb37d52d0a34fa20ceded920f1264f0c7:
  47668784448 passed all three jobs including native FFI, Swift macOS/iOS
  build/test and version guard. The previous run failed on inherited
  lipo argument order; this was corrected on the isolated branch. This
  branch builds on the pending Swift Board96 migration, not main.
- Prior contributor independent review: CBVault PR 17, no blocking geometry
  issues. New move-event and variant APIs submitted for separate review.

## Reproduction
Use the exact candidate. Build with cargo build --locked --example
native_board_ab, or compile the standalone variant_event_exhaustive.rs
against the exact matching debug libgigachess rlib and dependency path
with rustc --edition=2021 -O --extern gigachess=<rlib> -L dependency=<deps>.
Run it and expect the exact counts above. The source is kept here rather
than changing the already tested product revision.

## Performance disposition
The prior focused run 47667409572 cleared Windows ARM64 drift and
confirmed threshold benefit on four tested platforms, but macOS ARM64
same-binary controls remained noisy. Final exact candidate's paired
47668079539 and focused 47668993291 are the authoritative final performance
receipts. New focused measurements alternate ABBA/BAAB, both-binary
controls, and collect child CPU time and Darwin text section checks.
Preserve all raw results, including slower measurements; do not infer
no regression solely from unchanged hot-path source. The final review
must consider timing noise, code generation/layout and actual effect
on existing clients. Dense SEE remains exact with variable runtime;
selective filters and threshold queries are recommended.

## Migration
Use parse_fen_with_variant and authoritative record variant metadata
instead of guessing from FEN; preserve existing hashes and moves2.
Use MoveEvent::from_validated at the pre-move callback, or MoveEvent::legal
for untrusted input. Compare actual destination separately from encoded
rook-origin castling word. No physical DB schema or query classifiers
are introduced.

No publication, production merge or production dependency change.
