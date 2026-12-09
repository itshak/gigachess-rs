## Context

Production comments explicitly identify upstream adaptations, while the downloaded crate ships only the project copyright. The manifest also admits diagnostic experiments.

## Goals / Non-Goals

Cargo packaging and release process. Any change to archive contents requires new qualification and hash.

## Decisions

Map each credited adaptation to a revision and actual license, ship required upstream notices, make example inclusions explicit, and declare the tested consumer MSRV. Verify normalized manifest and archive contents after packaging.

## Risks / Trade-offs

Check every source attribution and fixture, compile all retained targets, verify rustdoc and MSRV and run the exact-hash dry-run after qualification passes.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
