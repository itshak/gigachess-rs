## Why

Strict text and native binary constructors accept different en-passant and active castling metadata. An impossible EP capture reaches checked play.

## What Changes

Share structural metadata checks after placement and before cache derivation. An EP target needs an empty destination, correct rank and opposing pawn behind it. Do not require an adjacent capturer. Validate active rook and king home rank for each side. Preserve explicitly relaxed analysis behavior with documented admission rules.

## Capabilities

### Modified Capabilities

- `mirrored-core-contract` extends the existing requirements for this behavior.

## Impact

FEN and Board96 import, repetition identity, database codecs. Preserve existing keys for valid positions.
