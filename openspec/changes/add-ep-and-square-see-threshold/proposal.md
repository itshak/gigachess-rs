## Why
The independent pre-publication review identified repeated legal EP
computation in ChessDB and the need for square-oriented threshold SEE.

## What Changes
Expose existing legal EP computation and a bounded square SEE threshold
query. Preserve binary and hash contracts.

## Capabilities
### New Capabilities
- `legal-ep-square-see`: reusable native primitives.

### Modified Capabilities
None.

## Impact
Additive Rust API. No database predicates, rule changes or publication.
