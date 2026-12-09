## Why

The same FEN is parsed for each input game to position_stats. One million short games magnify identical parsing and hashing work.

## What Changes

Parse once before the sequential or Rayon fold and copy the 96-byte immutable board per game. Reuse the existing per-game legality and statistics logic. Add a typed-start entry if consumers need variant-preserving input. Preserve empty output on a malformed start for the existing entry.

## Capabilities

### Modified Capabilities

- `turbochess-rs-database-codecs` extends the existing requirements for this behavior.

## Impact

Position statistics callers. No wire changes or mandatory Rayon. The experiment is isolated from the RC.
