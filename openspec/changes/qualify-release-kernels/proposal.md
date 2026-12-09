## Why

Five completed release jobs report adverse intervals. Current materialization checks consume a length and timing receipts alone cannot distinguish code generation from run order or different outputs.

## What Changes

Keep the existing per-cell gate. Add an untimed ordered-output oracle and a materialization benchmark with externally observable contents. Isolate a single source change per experiment, archive disassembly, exact flags and CPU, and evaluate independent runners and A/A drift.

## Capabilities

### Modified Capabilities

- `rust-release-validation` extends the existing requirements for this behavior.

## Impact

Release gate, benchmarks and review evidence. An incomplete platform or wider confidence interval cannot authorize publication.
