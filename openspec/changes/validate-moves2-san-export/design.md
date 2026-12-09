## Context

A final odd byte is silently discarded, and invalid occupied-origin moves can panic before the fallible exporter runs checked play.

## Goals / Non-Goals

Database exporters and diagnostics. Preserve input byte order, canonical castling and valid SAN.

## Decisions

Reject a nonempty chunks_exact remainder with its ply index. Validate and advance once on the current board, retain the pre-move board for the SAN body and read the suffix from the coherent post-move board. Construct owned error strings lazily.

## Risks / Trade-offs

Cover odd suffix after a valid word, zero-length input, invalid geometry, null in check, black-to-move starts and Chess960. Compare exact output to the existing split SAN oracle.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
