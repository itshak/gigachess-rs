## 1. Contract
- [x] 1.1 Pin v0.2.0 source/package and previous benchmark data; assert 96-byte size, 32-byte alignment and exact field offsets on supported ABIs.
- [x] 1.2 Resolve Board96 field/sentinel semantics, canonical absent rights, editor/empty setup, EP, clocks/overflow and cache integrity with JS; freeze identical spec and fixture version.
- [ ] 1.3 Audit native API and compatibility facade, old docs and downstream dependency versions; document selected names and versioning.

## 2. Safe direct codec
- [x] 2.1 Implement explicit little-endian Board96 encode into caller-owned buffer and owned snapshot; zero reserved bytes and canonicalize absent rights, reject stale caches.
- [x] 2.2 Implement checked decode with lengths/enums/flags/masks/kings/rights/EP/clocks/cache validation and atomic error; trusted fast decode only if safe and benchmarked.
- [x] 2.3 Add exact binary roundtrip, arbitrary byte offset, corruption, overflow, full per-ply shared golden fixture tests with JS; verify fixture digest and no FEN roundtrip.
- [ ] 2.4 Preserve native Copy Board, direct move/undo/replay, private perft and hashes; test all 960, deep perft, moves2/SAN/UCI/null/repetition and shared reference fixtures.

## 3. Consumers and evidence
- [ ] 3.1 Benchmark codec versus FEN boundary and native movegen/mutation/copy/replay/notation/perft vs v0.2.0; no >5% critical repeatable regression absent owner exception.
- [ ] 3.2 Run cargo fmt/check/clippy/test, release contracts and multi-OS/arch performance CI; record results and validate matching JS candidate.
- [ ] 3.3 Upgrade actual CBVault consumers to pinned candidate gigachess dependency, verify Cargo.lock and native Board reuse, CBH/2CBH/CTG/position keys and old DB data.
- [ ] 3.4 Upgrade actual BlindBase backend dependency and compact board_bytes direct decode/encode bridge; validate puzzles/drills, game search/replay and tandem GUI/MCP integration on aiserver; no private GitHub CI.
- [ ] 3.5 Coordinate GigaBoard and BlindBase frontend candidate binary exchange and package migration with JS change; verify no stale dependency or duplicate authoritative engine.

## 4. Release
- [ ] 4.1 Update native/binary documentation, ADRs, mirrored spec, changelog, migration, repo metadata and crate version 0.2.1 if public API ships; preserve prior release evidence.
- [ ] 4.2 Verify exact final CI, clean package install, shared fixture digest and downstream revisions; resolve outstanding acceptance jointly.
- [ ] 4.3 Merge validated candidate and publish through normal release workflow only after acceptance; verify crates.io/GitHub and downstream resolved versions, archive paired work when complete.

Local codec/field import and fixtures implemented. Native full release and downstream checks remain open; cross-ABI CI has passed (46287944560). Benchmark acceptance, full application migration and release remain open.

Library release requested after disclosure of performance tradeoffs. Two five-runner Board96 matrices passed; final production source matches 6bb7576d. JS fixture digest matches. Native performance exceptions and full downstream app qualification remain explicitly recorded rather than marked complete.

Owner explicitly selected 0.2.1 instead of 0.3.0 for the same native code. The release workflow cancellation raced registry publication of 0.3.0; retain an audit trail and correct the published version without claiming that 0.3.0 never existed.

Publication verified 2026-11-29: v0.3.0 tag fcba638e. Release run
46298050910 retry logs show release all-features tests, dry-run packaging,
crates.io upload and GitHub Release creation succeeded. Run summary
reported cancelled inconsistently with the retry logs; direct cargo info
download and GitHub release API independently verified 0.3.0.
Main CI 46298251252 passed all three OS jobs including all-feature
checks, clippy, tests and benchmark compilation. Global rustfmt check
reports pre-existing differences in unchanged files. No downstream or
performance exception task was falsely marked complete.

Intended release 0.2.1 published and independently verified on 2026-11-29.
Tag b7ebefe0; release workflow 46298662194 passed all 180 enabled tests
(11 ignored), crate dry run, publication and index verification. Registry
checksum dc87840298b2ca61fb42b9bf20d21b6ea444113f76a061baae7478a9f49e67f2.
38 downloaded Rust source/test files match the release tag byte-for-byte.
The accidental 0.3.0 remains immutable and unyanked: guarded correction
run 46299054267 returned HTTP 403 because the publisher token lacks yank
permission. Owner action is required to yank 0.3.0; do not claim that
0.2.1 is the highest non-yanked version yet. Historical benchmarks and
outstanding downstream qualifications remain documented.
