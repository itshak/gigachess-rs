# Native attack geometry and static exchange evaluation
## Why
CBVault and PlyByte need reusable attack geometry and exchange primitives without embedding database predicates in the chess core.
## What changes
Add opt-in geometry and see modules. Reuse existing slider/leaper tables, pin masks, and Board96; no change to representation, move encoding or hot-path calls. Separate geometric attacks from actual legal captures. Implement bounded-by-material-depth optional-stop exchange minimax, with legal and geometric modes.
## Impact
Additive Rust API; no wire-format version change. No automatic publication or production merge. JS/Swift API parity is a separate conformance task. Qualification requires independent coordinate and full legal-movegen reference tests, existing regressions and paired public CI benchmarks.
