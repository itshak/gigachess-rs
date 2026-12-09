## Why

Production comments explicitly identify upstream adaptations, while the downloaded crate ships only the project copyright. The manifest also admits diagnostic experiments.

## What Changes

Map each credited adaptation to a revision and actual license, ship required upstream notices, make example inclusions explicit, and declare the tested consumer MSRV. Verify normalized manifest and archive contents after packaging.

## Capabilities

### Modified Capabilities

- `rust-release-validation` extends the existing requirements for this behavior.

## Impact

Cargo packaging and release process. Any change to archive contents requires new qualification and hash.
