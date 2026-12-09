## Why

A final odd byte is silently discarded, and invalid occupied-origin moves can panic before the fallible exporter runs checked play.

## What Changes

Reject a nonempty chunks_exact remainder with its ply index. Validate and advance once on the current board, retain the pre-move board for the SAN body and read the suffix from the coherent post-move board. Construct owned error strings lazily.

## Capabilities

### Modified Capabilities

- `turbochess-rs-database-codecs` extends the existing requirements for this behavior.

## Impact

Database exporters and diagnostics. Preserve input byte order, canonical castling and valid SAN.
