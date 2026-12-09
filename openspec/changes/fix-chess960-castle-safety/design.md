## Context

A relocated rook can shield the starting king in the castling legality probe. Checked replay can consequently disagree with legal generation.

## Goals / Non-Goals

Board::castle_path and checked play, SAN and move-event consumers. Direct comparison must use original occupancy even on cache-skipping lanes.

## Decisions

Test the original king square with original occupancy, test intermediate king squares with the moving king removed and the rook in its original location, then validate the destination against final occupancy. Account for stationary and swapping pieces. Keep king-to-initial-rook encoding.

## Risks / Trade-offs

Duplicate the exception on Black’s home rank and in the JS mirror. Enumerate starting, crossing, destination and stationary-king cases against an independent oracle.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
