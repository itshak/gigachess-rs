<p align="center">
  <img src="./assets/logo.png" width="220" alt="GigaChess Logo" />
</p>

<h1 align="center">GigaChess</h1>

<p align="center">
  <strong>High-performance Rust chess rules and compact replay — MIT licensed.</strong><br>
  PEXT / Fancy Magic bitboards, fast perft, 16-bit <code>moves2</code> binary replay engine, compact 96-byte positions, checked binary interchange with JavaScript, and allocation-free core move generation.
</p>

<p align="center">
  <a href="https://github.com/itshak/gigachess-rs/actions/workflows/ci.yml"><img src="https://github.com/itshak/gigachess-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/gigachess"><img src="https://img.shields.io/crates/v/gigachess?style=flat-square&color=blue" alt="crates.io version"></a>
  <a href="https://docs.rs/gigachess"><img src="https://docs.rs/gigachess/badge.svg" alt="docs.rs"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square" alt="License: MIT"></a>
</p>

---

> Designed as the high-performance backend engine for large-scale chess database
> workstations, master game indexing, and search front-ends.
>
> 🌐 **Looking for JavaScript or TypeScript?** Check out [**`gigachess` (JS/TS)**](https://github.com/itshak/gigachess) — a high-performance pure TypeScript chess library with chess.js/chessops-style interfaces and the same Board96 binary format. Available on [npm](https://www.npmjs.com/package/gigachess).

## Release status

The current published Rust crate is **0.4.1** ([crates.io](https://crates.io/crates/gigachess)).
The **0.5.0 release candidate** addresses independent safety and cache-contract
review findings. Parallelism becomes opt-in, square and move-list construction
are checked, and cache-skipping lanes have an explicit restoration boundary.
Use [the published 0.4.1 documentation](https://docs.rs/gigachess/0.4.1/gigachess/)
for that version. No 0.5.0 publication is authorized yet.
See [migration](MIGRATION.md) and [release qualification](docs/release-0.5.0.md).
Historical performance results below apply only to the versions, platforms
and workloads measured.

## Features

- **Bitboards** — native `u64` piece sets with const-computed knight/king/pawn
  attack tables and precomputed 64×64 `BETWEEN`/`LINE` ray tables for O(1)
  check and pin verification.
- **Sliding attacks** — hardware `PEXT` (BMI2) under the `pext` feature with a
  cache-compact Fancy Magic fallback (~800 KB rook + 41 KB bishop tables) on
  ARM / Apple Silicon; BMI2 support is detected at runtime and the magic path
  is used transparently when unavailable.
- **16-bit moves2** — every move packs into a `u16`
  (`from | to << 6 | promo << 12`, promo: 0=none, 1=N, 2=B, 3=R, 4=Q), enabling ultra-dense binary database storage (2 bytes per ply). Castling moves use king-from → rook-square wire format (`e1h1`, `e1a1`, `e8h8`, `e8a8` for standard chess, and king → initial rook square for Chess960).
- **Fully legal move generation** — check/pin-aware generation into a
  stack-allocated `ArrayVec<Move, 256>` (512 bytes, zero heap allocations).
- **Incremental Zobrist** — Polyglot book-format-compatible hashing maintained
  in full-state move application, verified against the canonical startpos
  vector `0x463b96181691fc9c`.
- **Batch replay** — `replay_moves2_batch` replays millions of stored games in
  in parallel with the opt-in `parallel` feature, and serially by default (see [ADR-002](openspec/adr/002-parallel-replay-with-rayon.md)).
- **Codecs** — branchless FEN parser/formatter and a zero-allocation SAN
  parser/disambiguator; byte-identical rendering to shakmaty `SanPlus`
  (differential-tested over thousands of random games).
- **Chess960** — full Fischer Random support: castling rights as rook squares,
  path-based castling legality (incl. adjacent king+rook swap castling),
  X-FEN / Shredder FEN dialects, and 16 per-rook-file castling Zobrist keys
  (`color.index() * 8 + file`: standard a/h files map to Polyglot keys 768..771;
  files b..g derived via deterministic splitmix64 seed `0x00C0_FFEE_DABA_D00D`)
  that keeps standard-chess Polyglot parity ([ADR-003](openspec/adr/003-chess960-castling-hashing-and-breaking-encodings.md)).
- **Database batch APIs** — `parse_movetext_to_moves2` (PGN import without
  intermediate strings), `moves2_to_san_movetext`, incremental
  `replay_moves2_hashes`, and a `position_stats` builder (serial by default, parallel on request)
  ([MIGRATION.md](MIGRATION.md) covers adopting apps).
- **Reachability pruning & trusted replay** — `ReachSignature` provides O(1) early-stop
  pruning for database position search based on home-rank pawn invariance, material conservation,
  and promotion budgets; `replay_moves2_trusted` replays validated binary games with
  full cached position state and per-ply `Flow` callbacks.
- **Attack geometry and SEE** — allocation-free warmed geometric attack counts, legal capture origins, pins, x-rays, discovered attacks and target-local exchange evaluation with configurable material units and explicit legal/geometric modes. See [native geometry and SEE](docs/native-geometry-see.md).
- **Engine API** — `Board` is plain data and `Copy`; `pseudo_legal_moves()`
  for engines with their own legality filters.

## Native attack geometry and static exchange evaluation

Use these additive Rust APIs when implementing search predicates or analyzing a capture. They do not add state to Board96.

```rust
use gigachess::{fen::parse_fen, geometry, see, Color, Move, Square};

let b = parse_fen("4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1").unwrap();
let d5 = Square::from_alg("d5").unwrap();
let c4 = Square::from_alg("c4").unwrap();
let attackers = geometry::geometric_attackers(&b, d5, Color::White);
assert_eq!(attackers.count_ones(), 2);
assert_eq!(see::evaluate_at_least(&b, Move::capture(c4, d5),
    see::MaterialValues::default(), see::ExchangeMode::Legal, 0), Some(true));
```

Geometric attacks include pinned attackers and friendly occupied targets; legal capture origins use the current side to move. SEE is an optional-stop, target-only material exchange model, not a complete tactical evaluation. Dense exchanges may take much longer than ordinary captures. Prefer the threshold API when only a material bound is needed. Historical benchmark tables below are not claims of newly measured competitive performance for 0.5.0.

### Legal EP and threshold square SEE

Use `Board::legal_en_passant()` for repetition/exact-position identity, not the raw FEN EP field. Use `see::evaluate_square_at_least` for threshold predicates without evaluating every capture branch exactly. `None` means no admissible capture; `Some(false)` means an admissible capture exists but fails the threshold.

## Explicit variant and native move facts

Use `fen::parse_fen_with_variant(fen, Variant::Chess960)` for a
castling-free Chess960 position or when authoritative ruleset metadata
is available. `Board::variant()` and `Board::with_variant` use the
existing Board96 v1 byte 78. Plain FEN is not a lossless serialization
of variant identity; keep it alongside FEN or store Board96.

`move_event::MoveEvent::from_validated` extracts native move facts
from a pre-move board and trusted moves2 word without replaying or
generating moves. Its legal/pseudo-legal alternatives validate untrusted
input. Actual castling endpoints, capture square and resulting role are
explicit. See [examples and semantics](docs/native-geometry-see.md).

## Board96 v1 — checked binary interchange

The Board96 codec is documented in the published [v0.3.0 source](https://github.com/itshak/gigachess-rs/tree/v0.3.0) and on this branch. The benchmarks below are versioned historical evidence. Version 0.3.1 corrects null-move clocks without changing the binary layout.

The native `Board` retains its 96-byte size and 32-byte alignment. The
new checked little-endian codec exchanges the same 96-byte payload with
GigaChess TypeScript 0.7.0. The binary contract is explicit, not a cast
of native memory; it validates masks, rights, clocks, hash and checkers.
Use `Board::to_board96`, `Board::encode_board96_into`,
`Board::from_board96` or `Board::from_board96_fields` for checked
interoperability. Compact moves2 and stored database formats remain
unchanged. See [Board96 evidence](docs/research/board96-initial-implementation.md).

Two five-platform runs passed correctness. Checked binary decoding was
6.6–8.2× faster than FEN parsing on the repeat run:

| Platform | FEN decode (ns/position) | Board96 decode (ns/position) | Speedup |
|---|---:|---:|---:|
| Linux x64 | 237.2 | 33.0 | 7.19× |
| Linux ARM64 | 241.4 | 35.6 | 6.78× |
| Windows x64 | 305.6 | 40.0 | 7.64× |
| Windows ARM64 | 243.3 | 36.7 | 6.62× |
| macOS ARM64 | 260.4 | 31.6 | 8.24× |

Native replay and move generation showed some slower platform-specific
measurements against 0.2.0 (macOS checked replay 0.721×, movegen 0.843×;
Windows x64 trusted replay 0.687×). These are noisy paired measurements,
not a proven causal cost of the codec. See the [full raw repeat results](benchmarks/board96-results/run-46296001537).
The 0.2.0 competitive results below are historical, not a new 522-case
competitive measurement of 0.2.1.

## Performance — v0.2.0

**488 of 522 strict benchmark wins (93.5%), 1.66× faster overall than v0.1.11.**
GigaChess leads the tested peers in legal move counting, SAN, FEN writing,
full perft and Chess960 move generation on every tested environment.
84 cases are at least 2× faster than the fastest eligible peer.
The board is 96 bytes (previously 144 bytes). A thread-local counting allocator
verified zero heap allocation/reallocation in warmed move generation, counting,
full make/unmake and depth-2 perft on standard, promotion/EP and Chess960 positions.

[Full versioned report, all 522 individual scenarios, raw repeated samples and runner metadata](https://github.com/itshak/gigachess-rs/tree/main/benchmarks/competitive/results/release-0.2.0).
[Successful six-platform CI](https://github.com/itshak/gigachess-rs/actions/runs/46241520619).
Tests compare the production candidate e18007e2 with v0.1.11 using the same
pinned harness and paired ABBA repetitions, not historical experimental peaks.

### Six-platform results

| Platform | W / T / L | >=3% wins | >=2x wins | Baseline geomean |
|---|---:|---:|---:|---:|
| macos-15-native | 80 / 0 / 7 | 79 | 14 | 1.623x |
| ubuntu-24.04-arm-native | 78 / 0 / 9 | 78 | 12 | 1.651x |
| ubuntu-24.04-native | 83 / 0 / 4 | 81 | 16 | 1.673x |
| ubuntu-24.04-pext | 80 / 1 / 6 | 74 | 17 | 1.680x |
| ubuntu-24.04-portable | 83 / 0 / 4 | 78 | 13 | 1.728x |
| windows-2025-native | 84 / 0 / 3 | 78 | 12 | 1.632x |
| ALL | 488 / 1 / 33 | 468 | 84 | 1.664x |

### Complete workload comparisons (ns per reported unit)

Peer-specific means use only cases with both measurements; coverage is shown as n. Case-level values are in scenarios.tsv. Comparisons within a workload use the same operation and case.

| Workload | GigaChess | v0.1.11 | Shakmaty | Cozy-Chess | Ultrachess | chess | Ferrum | Strict W/T/L | vs fastest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| apply_children_full | **10.736** | 22.784 | 18.844 (n=36) | 14.529 (n=36) | 53.330 (n=36) | 14.064 (n=36) | 15.984 (n=36) | 35 / 0 / 1 | 1.265x |
| chess960_materialize | **2.460** | 3.063 | 4.272 (n=12) | 3.911 (n=12) | N/A | N/A | N/A | 12 / 0 / 0 | 1.484x |
| chess960_perft_d3 | **1.630** | 2.491 | 4.420 (n=12) | 2.437 (n=12) | N/A | N/A | N/A | 12 / 0 / 0 | 1.495x |
| corpus_count | **33.001** | 38.489 | 190.149 (n=12) | 71.952 (n=12) | 44.803 (n=12) | 84.755 (n=12) | 89.464 (n=12) | 12 / 0 / 0 | 1.358x |
| corpus_materialize | **132.595** | 138.328 | 201.916 (n=12) | 183.011 (n=12) | 154.988 (n=12) | 249.714 (n=12) | 172.687 (n=12) | 12 / 0 / 0 | 1.169x |
| corpus_uci_sorted | **959.293** | 2330.181 | 1927.552 (n=12) | 2635.334 (n=12) | 1972.939 (n=12) | 2565.647 (n=12) | 1419.161 (n=12) | 12 / 0 / 0 | 1.479x |
| count | **0.947** | 1.278 | 4.201 (n=36) | 1.720 (n=36) | 1.618 (n=36) | 2.264 (n=36) | 1.864 (n=36) | 36 / 0 / 0 | 1.551x |
| fen_parse | **170.483** | 188.565 | 229.140 (n=36) | 241.760 (n=36) | 206.642 (n=36) | 285.301 (n=36) | 218.283 (n=36) | 36 / 0 / 0 | 1.177x |
| fen_write_native_ep | **69.350** | 106.269 | 289.754 (n=36) | 661.759 (n=36) | 128.686 (n=36) | 2029.108 (n=36) | 156.224 (n=36) | 36 / 0 / 0 | 1.852x |
| make_unmake_full | **14.846** | 22.873 | N/A | N/A | 18.712 (n=36) | N/A | N/A | 34 / 0 / 2 | 1.260x |
| materialize | **2.242** | 2.607 | 4.813 (n=36) | 3.641 (n=36) | 3.425 (n=36) | 5.626 (n=36) | 3.898 (n=36) | 36 / 0 / 0 | 1.442x |
| perft_bulk_d4 | **1.232** | 1.748 | 4.915 (n=36) | 2.043 (n=36) | 1.649 (n=36) | 2.810 (n=36) | 2.477 (n=36) | 32 / 0 / 4 | 1.330x |
| perft_full_d3 | **9.011** | 22.979 | 14.707 (n=36) | 16.435 (n=36) | 14.508 (n=36) | 20.262 (n=36) | 18.383 (n=36) | 36 / 0 / 0 | 1.534x |
| polyglot_key | **0.573** | 0.590 | 19.866 (n=12) | N/A | N/A | N/A | N/A | 12 / 0 / 0 | 34.646x |
| polyglot_recompute | **12.963** | 19.214 | 19.783 (n=12) | N/A | N/A | N/A | N/A | 12 / 0 / 0 | 1.526x |
| repetition_key | **0.983** | 1.326 | 20.266 (n=12) | N/A | N/A | N/A | N/A | 12 / 0 / 0 | 20.609x |
| replay_checked_native | **22.863** | 37.617 | 49.614 (n=12) | 24.673 (n=12) | 187.237 (n=12) | 176.435 (n=12) | 212.560 (n=12) | 10 / 0 / 2 | 1.079x |
| replay_trusted_native | 11.897 | 23.654 | **8.726 (n=12)** | 18.339 (n=12) | 19.539 (n=12) | 25.033 (n=12) | 25.945 (n=12) | 4 / 0 / 8 | 0.733x |
| san_parse_all | **24.484** | 47.955 | 45.464 (n=36) | N/A | 106.628 (n=36) | N/A | N/A | 36 / 0 / 0 | 1.838x |
| san_render_native | **16.227** | 33.814 | 169.586 (n=36) | N/A | 41.239 (n=36) | N/A | N/A | 36 / 0 / 0 | 2.541x |
| snapshot | **1.297** | 2.162 | 2.232 (n=36) | 1.433 (n=36) | 4.010 (n=36) | 1.444 (n=36) | 1.414 (n=36) | 20 / 1 / 15 | 1.033x |
| startpos | **1.621** | 205.553 | 1.990 (n=6) | 123.757 (n=6) | 227.826 (n=6) | 305.399 (n=6) | 235.868 (n=6) | 5 / 0 / 1 | 1.228x |

### Interpretation and limitations

Lower ns/unit is better; bold denotes the lowest aggregate latency among the eligible
current libraries (not a claim of every individual case winning). The final column
uses the fastest eligible peer separately for each case, not the minimum of
aggregate columns. N/A indicates unsupported or unmeasured operations. Different
coverage and native output contracts constrain cross-library comparisons.

- 468 decisive wins, 34 near-ties and 20 decisive losses with a multiplicative 3% band.
- Shakmaty leads native trusted replay overall: it consumes enriched native moves
  and does not maintain the same incremental position caches. GigaChess is 1.99×
  faster than its own previous trusted replay. In matched-output lanes both
  libraries produce per-ply Polyglot keys/checkers: GigaChess is 3.82× faster
  (keys only) and 3.12× faster (keys and checkers), geometric means over 12
  cases each. Native trusted input may be preprocessed; see the separate
  [focused replay research](https://github.com/itshak/gigachess-rs/blob/main/docs/research/release-0.2.0-candidate.md).
- Snapshot copying is competitive but not universally fastest; 15 losses and one
  exact tie. See the complete report for all 33 strict losses and 10 >3% baseline
  regressions. Generic portable promotion materialization is 0.831× vs v0.1.11
  (still 1.072× vs the fastest peer); accepted as a localized trade-off, not hidden.
- Cached key reads and recomputation are distinct operations. Native FEN output
  and preprocessed replay input contracts are labeled separately.
- Cold first use (fresh process, seven samples) is 5–15 microseconds across the
  six runners; board footprint is 96 bytes. Neither is a hardware cache-miss metric.
  Cold timing excludes process launch and includes the measured first-use operation.
- Competitors: Shakmaty 0.30.0, Cozy-Chess 0.3.4, chess 3.2.0, Ultrachess
  ddc2e95, Ferrum cd46b93. Exact revisions and methodology are in the harness.
- Compiler: Rust 1.97.1 / LLVM 22.1.6, release LTO fat; generic x86 vs native
  and BMI2 PEXT explicitly separated. Runners: Xeon 6975P-C (Linux x86),
  Neoverse-N2 (Linux ARM), Apple M1 virtual (macOS), EPYC 7763 (Windows).
  Corpus: fixed position cases, seeded games and 300 CC0 Lichess games.
  Individual repeat spread and exact runner configuration are archived.

### Reproducing benchmarks

```bash
cargo bench --locked --bench vs_libraries
cargo bench --locked --bench perft_bench
cargo bench --locked --bench codec_bench
cargo run --release --locked --manifest-path benchmarks/competitive/Cargo.toml --features candidate-api
```

See [the competitive harness](https://github.com/itshak/gigachess-rs/tree/main/benchmarks/competitive) for paired
baseline/candidate reproduction. The 93.5% claim applies only to
this measured matrix, not every library, architecture or workload.

## Installation

After 0.5.0 is published, add this to your `Cargo.toml`:

```toml
[dependencies]
gigachess = "0.5"
```

To enable hardware BMI2 PEXT acceleration on supported x86_64 CPUs:

```toml
[dependencies]
gigachess = { version = "0.5", features = ["pext"] }
```

The default graph uses only arrayvec as a normal dependency. To opt into
Rayon batch processing:

```toml
[dependencies]
gigachess = { version = "0.5", features = ["parallel"] }
```

Use both features if both are required. This is a std library, not a no_std
crate. The former std, simd and bitflags flags have been removed.

## Usage

```rust
use gigachess::{Board, Move, Square};

let mut board = Board::startpos();
let e2 = Square::from_alg("e2").unwrap();
let e4 = Square::from_alg("e4").unwrap();

for mv in board.legal_moves() {
    println!("{}", mv); // UCI notation, e.g. "e2e4"
}

board.play(Move::new(e2, e4, None)).unwrap();
println!("FEN: {}", board.to_fen());
println!("Zobrist: {:#x}", board.zobrist());
```

## Native replay and cache contracts

For untrusted moves, use checked play or replay_moves2_stream. Trusted
make/replay methods require legal words for the exact starting position;
they are not validation routines. A logically valid board can have stale
derived caches when using deliberately lean make/undo lanes.

- Full play/make maintains both Polyglot and checkers; hashed maintains
  only Polyglot; checkered maintains only checkers; fast maintains neither.
- Do not switch into a cached lane expecting it to repair a stale cache.
  Call Board::refresh_caches() at the boundary. Perft operations also
  skip clocks; cache restoration does not repair skipped clocks.
- Board equality compares logical state, including clocks and variant,
  not derived caches. It is not repetition equivalence.
- Board96 checked encoding rejects stale/invalid state; preserve the
  existing wire format and use direct Board96Fields for native imports.

See [the detailed cache and input contract](docs/cache-contract.md).

## Testing

```bash
cargo test --locked --no-default-features            # default serial suite
cargo test --locked --all-features                   # optional parallel / PEXT
cargo test --release --test perft -- --ignored    # deep perft (d5/d6 reference counts)
cargo test --release --test replay -- --ignored   # 100,000-game batch replay parity
cargo test --features pext                        # PEXT code path (BMI2 CPUs)
```

The move generator is validated against the standard reference suites
(startpos d6 = 119,060,324; Kiwipete d5 = 193,690,690; CPW positions 3–6) and
cross-checked against independent oracles. Chess960 perft and FEN handling are
differential-tested against python-chess (23,907 positions,
`scripts/diff_python_chess.py`); SAN rendering against shakmaty
(`tests/san_parity.rs`).

## Related chess libraries

Building a native backend or a full-stack chess application? Keep the chess rules in Rust and use the matching pure JavaScript/TypeScript implementation in the frontend. CBVault already uses the Rust core for native ChessBase game replay.

| Project | Use it for |
|---|---|
| [GigaChess JS/TS](https://github.com/itshak/gigachess) | Pure JavaScript/TypeScript chess rules, move generation and game replay in browsers or Node.js |
| **GigaChess Rust (this library)** | Native chess rules, legal move generation and high-throughput game replay |
| [GigaBoard](https://github.com/itshak/gigaboard) | Accessible, high-performance React chessboard UI |
| [CBVault](https://github.com/itshak/cbvault) | Read ChessBase databases and opening books, search games and export PGN |

Board96 v1 is a canonical 96-byte little-endian position format shared by GigaChess JS/TS and Rust, alongside the 16-bit `moves2` encoding. A web or desktop frontend and a Rust backend can exchange compatible positions using the checked binary codecs instead of repeatedly formatting and parsing FEN. This is a wire-format contract, not a guarantee about JavaScript object size, native memory layout, network latency or compatibility with older releases.

These four projects are MIT-licensed and separately distributed. You do not need to adopt the entire stack; each package brings only its own dependencies.

## Architecture

GigaChess is designed under strict performance invariants codified in formal Architecture Decision Records ([ADRs](openspec/adr/)):

- **[ADR-001](openspec/adr/001-maximum-performance-and-native-api.md)**: Maximum Performance Primacy & Native API Architecture
- **[ADR-002](openspec/adr/002-parallel-replay-with-rayon.md)**: Parallel Batch Replay Engine with Rayon Work-Stealing
- **[ADR-003](openspec/adr/003-chess960-castling-hashing-and-breaking-encodings.md)**: Chess960 Castling, Incremental Hashing, and 16-Bit Packed `moves2` Format
- **[ADR-004](openspec/adr/004-ultra-performance-parity.md)**: Cache Line Optimization and 144-Byte `#[repr(C)]` Plain-Data State
- **[ADR-005](openspec/adr/005-all-axis-maximum-performance.md)**: All-Axis Leadership, Zero-Allocation SAN Parser, and Compile-Time Path Bitmasks
- **[ADR-006](openspec/adr/006-skipped-caches-and-rendering-seams.md)**: A Skipped Cache Is Part of the API (`play_fast` leaves `checkers` stale), and SAN Rendering Is Split at the Seam (`move_to_san_body` + `check_mate_suffix`)
- **[ADR-007](openspec/adr/007-native-first-performance-versioning-and-shared-board.md)**: Native-first performance, versioning, migration and shared Board design

## Contributing

Contributions are welcome! Please review [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on coding style, benchmark regression checks, and our 100% permissive MIT licensing policy. All participants are expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

MIT — see [LICENSE](LICENSE). All table data (Zobrist keys, magic numbers)
is either generated at runtime with fixed seeds or taken from public format
specifications.

---

## Shared JavaScript/Rust chess rules contract

`gigachess` (this Rust crate) and the independent pure TypeScript
[`gigachess`](https://github.com/itshak/gigachess) share the same moves2 word
layout, promotion codes, canonical king-to-initial-rook-square castling wire,
null-move sentinel `0xffff`, Polyglot vector keys, and seeded Chess960
castling-file keys. Neither package depends on the other or on WebAssembly.
See the identical [mirrored contract](openspec/changes/dual-engine-hardening-20261123/specs/mirrored-core-contract/spec.md)
and the golden `tests/data/position-keys-v1.tsv` and `tests/data/moves2-v1.tsv`.

**Two different hashes serve different purposes:** `board.zobrist()` returns
canonical Polyglot and is appropriate for Polyglot opening books and cross-language
position keys; `board.repetition_key()` excludes en-passant when *no legal*
en-passant capture exists, which is required for FIDE repetition equivalence.
In particular, a geometrically capturable but pinned en-passant target may
contribute to the Polyglot hash and must not affect the repetition key. Both
hash methods require a state-maintaining move path, not `play_fast()` or slim
perft makes that explicitly skip hash maintenance.

`fen::parse_fen()` validates legal reachable positions, including the last
mover not leaving its own king in check. For deliberate synthetic positions
used to test checker-cache or null-move behavior,
`fen::parse_fen_allow_illegal()` is an explicit opt-in that skips only that
opponent-in-check validity check while retaining the FEN syntax and basic
piece validation.

Re-run the [Rust performance and rules audit](openspec/changes/dual-engine-hardening-20261123/research.md)
before relying on unqualified fastest claims beyond the documented historical
hardware and workload.

## ForcePly ecosystem

[ForcePly](https://github.com/forceply) develops interoperable chess infrastructure:
[GigaChess Rust](https://github.com/itshak/gigachess-rs) and
[TypeScript](https://github.com/itshak/gigachess) provide chess rules and compact board representations;
[ChessDB](https://github.com/forceply/chessdb) defines shared database contracts;
[CBVault](https://github.com/itshak/cbvault), [PlyByte](https://github.com/forceply/plybyte)
and [ScidVault](https://github.com/forceply/scidvault) provide native database implementations
at their respective published or development stages.
[PlyBridge](https://github.com/itshak/plybridge) is a conversion application in development.
Each project has independent release and qualification criteria.
