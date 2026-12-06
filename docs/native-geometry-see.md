# Native geometry and local exchange queries (experimental)
Baseline: fdd65da2f44cd65798faf22341f8a1ae47d26976 (0.3.1, null-move numbering correction).
No changes to Board96 or moves2. All squares use a1=0; Role order P,N,B,R,Q,K.
## Geometry
- `geometry::attacks_from`: hypothetical piece attacks, including first occupied endpoint.
- `geometric_attackers`, `attacker_counts`, `defenders`: ignore pins and turn. Counts are in Role order; defenders of an empty target are zero, so query an explicit color instead.
- `attackers_with_occupancy`: original board identities with occupancy changes; masks removed pieces; added blockers do not become attackers.
- `legal_capture_origins`: actual legal captures for board.turn(), including EP. Not a definition of legal defence of a friendly piece, and not a list of quiet moves. Use Board::is_legal for actual moves.
- `between`/ `line`: existing tables, zero for identical or unaligned squares.
- `absolute_pins`: orthogonal and diagonal masks relative to the selected king, independent of turn.
- `xray_from`/ `xray_attackers`: difference after explicit removal of blockers. `single_blocker_lines`: generic slider-blocker-target triples; at most 8.
- `newly_uncovered_attackers`/ `newly_uncovered_checkers`: compare before and after, reporting stationary same-color/same-role attackers newly hitting the same target square. For checks the target is the after-position king square. No claim of move causality when arbitrary positions are compared.

Relative pins and skewers are the same geometric line relation with different value/ownership interpretations. Search clients choose these rules, including whether the nearer piece is more valuable. Do not place tactical or database classifiers in the core.

Example: `geometry::single_blocker_lines(board, target, attacker_color)`; filter triples by blocker and target role/color. For a discovered attack during replay, retain the previous Board and compare the current Board via `newly_uncovered_attackers`.
## SEE
`see::evaluate(board, mv, MaterialValues::default(), ExchangeMode::Legal)` returns Option<i32> in caller-defined material units. Default P=100 N=320 B=330 R=500 Q=900. All values are nonnegative u16, king is never a material victim. `evaluate_square` chooses the best admissible initial capture to the square; None means no such capture, not zero. A negative result is a material deficit in this target-only model.
Both sides may decline further recaptures; a first move is forced. All available recapture origins and promotions are considered, with alpha-beta pruning. Pins and check evasion constrain legal mode. Geometric mode ignores king safety for non-king moves but king captures always require a geometrically safe destination. Kings cannot be captured. Occupancy and attacker identities are updated at each capture; en passant removes its off-target victim. Quiet moves (including quiet promotions), castling and null moves are not SEE inputs. After the first capture, all captures land on the same occupied target, so further en passant cannot occur.
The option to stop is modeled even in check: mate, forced evasions elsewhere, positional compensation and tactics away from the target are outside the model. No engine-evaluation or sacrifice-soundness claims. The exact target-local tree can have variable runtime; measure pathological branching before choosing it in latency-sensitive search paths. No dedicated threshold API until evidence justifies it.
## Cross-language
Rust is first. JS has existing attacks.ts/nativeMovegen96.ts and Board96; Swift has Board.swift and Moves2Codec.swift. Neither needs a wire-format change. Port API semantics and add common FEN/moves2/output vectors before exposing equivalents. Avoid exposing a subtly different SEE approximation under the same name.
## Qualification and release
Candidate is experimental until six-platform independent tests, existing regression suites and pinned paired ABBA measurements are accepted. New primitive timings are absolute (the baseline lacks the API). Existing workloads are identical baseline/candidate. No performance claim until results are available. After downstream API review and owner approval, merge then publish an additive 0.3.x Rust release, update pinned downstream dependencies, then qualify and release JS/Swift counterparts separately if needed.
