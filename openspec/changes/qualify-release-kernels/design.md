## Context

Five completed release jobs report adverse intervals. Current materialization checks consume a length and timing receipts alone cannot distinguish code generation from run order or different outputs.

## Goals / Non-Goals

Release gate, benchmarks and review evidence. An incomplete platform or wider confidence interval cannot authorize publication.

## Decisions

Keep the existing per-cell gate. Add an untimed ordered-output oracle and a materialization benchmark with externally observable contents. Isolate a single source change per experiment, archive disassembly, exact flags and CPU, and evaluate independent runners and A/A drift.

## Risks / Trade-offs

Repeat all adverse rows for both published and RC controls. Include checker-only hash work, count versus materialized output, SEE input-plane extraction and code layout controls individually.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
