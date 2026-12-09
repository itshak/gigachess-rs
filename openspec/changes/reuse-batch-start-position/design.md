## Context

The same FEN is parsed for each input game to position_stats. One million short games magnify identical parsing and hashing work.

## Goals / Non-Goals

Position statistics callers. No wire changes or mandatory Rayon. The experiment is isolated from the RC.

## Decisions

Parse once before the sequential or Rayon fold and copy the 96-byte immutable board per game. Reuse the existing per-game legality and statistics logic. Add a typed-start entry if consumers need variant-preserving input. Preserve empty output on a malformed start for the existing entry.

## Risks / Trade-offs

Run the independent paired short-game study, longer varied games, true serial and multi-worker workloads. Measure allocation, peak memory and binary size independently.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
