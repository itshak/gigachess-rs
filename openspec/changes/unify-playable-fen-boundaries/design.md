## Context

Strict text and native binary constructors accept different en-passant and active castling metadata. An impossible EP capture reaches checked play.

## Goals / Non-Goals

FEN and Board96 import, repetition identity, database codecs. Preserve existing keys for valid positions.

## Decisions

Share structural metadata checks after placement and before cache derivation. An EP target needs an empty destination, correct rank and opposing pawn behind it. Do not require an adjacent capturer. Validate active rook and king home rank for each side. Preserve explicitly relaxed analysis behavior with documented admission rules.

## Risks / Trade-offs

Pair each invalid FEN with its direct field representation. Keep legal EP without a capturer, pinned EP and valid exceptional Chess960 rights in shared golden fixtures.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
