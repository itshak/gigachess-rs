## Why

A relocated rook can shield the starting king in the castling legality probe. Checked replay can consequently disagree with legal generation.

## What Changes

Test the original king square with original occupancy, test intermediate king squares with the moving king removed and the rook in its original location, then validate the destination against final occupancy. Account for stationary and swapping pieces. Keep king-to-initial-rook encoding.

## Capabilities

### Modified Capabilities

- `turbochess-rs-chess960` extends the existing requirements for this behavior.

## Impact

Board::castle_path and checked play, SAN and move-event consumers. Direct comparison must use original occupancy even on cache-skipping lanes.
