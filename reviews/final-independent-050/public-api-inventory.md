# Proposed public API

Inventory from hosted all-feature rustdoc JSON, format 61, matched to the production tree at 35aa4270. Features are additive. Compiler-generated standard trait methods are represented by their type declarations. Explicit trait implementations, trait methods, re-exports, public fields, variants and constants appear below. Consult the JSON for source contracts and individual dispositions.

[Machine-readable API](evidence/public-api.json) · [Hosted rustdoc](https://github.com/itshak/gigachess-rs/actions/runs/48328658606)

## Stabilization decisions

Keep a single native Board, Move and Square across drivers. Keep checked Board96, explicit ruleset construction, Polyglot and repetition queries, legal and geometric facts, static sink dispatch, distinct checked and prevalidated actions and callback-controlled replay. Give exported raw index operations a documented domain. Type the distinction between a castling right mask and a right index before freezing the API. Expose typed board and byte-slice input for database operations and use usize for collection offsets or check conversion into wire-sized counters. Preserve engine access to raw bitboards and avoid a mandatory driver trait or allocator.

Consolidate the duplicate 256 bound and explicitly classify experimental perft and legacy table introspection. Validate real use of grouped targets and visitor adapters before deciding whether both traits warrant stabilization. Add a boolean legal-move query only after end-to-end early-exit measurements.

## src/attacks.rs

| Source | Item | Disposition |
|---|---|---|
| [L13](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L13) | `attacks` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L17) | `BETWEEN` | Retain in current layer; preserve representation and documented semantics. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L17) | `LINE` | Retain in current layer; preserve representation and documented semantics. |
| [L23](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L23) | `SliderTable` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L25](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L25) | `SliderTable::mask` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L27](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L27) | `SliderTable::magic` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L29](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L29) | `SliderTable::shift` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L31](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L31) | `SliderTable::base` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L33](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L33) | `SliderTable::attacks` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L37](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L37) | `Tables` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L38](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L38) | `Tables::rook` | Retain in current layer; preserve representation and documented semantics. |
| [L39](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L39) | `Tables::bishop` | Retain in current layer; preserve representation and documented semantics. |
| [L41](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L41) | `Tables::use_pext` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L66](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L66) | `tables` | Replace legacy owned-table inspection with a documented active-backend query after consumer review. |
| [L195](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L195) | `rook_attacks` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L241](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L241) | `bishop_attacks` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L296](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/attacks.rs#L296) | `queen_attacks` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |

## src/bitboard.rs

| Source | Item | Disposition |
|---|---|---|
| [L7](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L7) | `bitboard` | Retain in current layer; preserve representation and documented semantics. |
| [L11](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L11) | `popcount` | Retain in current layer; preserve representation and documented semantics. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L17) | `lsb` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L23](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L23) | `pop_lsb` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L31](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L31) | `bit` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L37](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L37) | `shift_up` | Retain in current layer; preserve representation and documented semantics. |
| [L43](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L43) | `shift_down` | Retain in current layer; preserve representation and documented semantics. |
| [L49](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L49) | `shift_left` | Retain in current layer; preserve representation and documented semantics. |
| [L55](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L55) | `shift_right` | Retain in current layer; preserve representation and documented semantics. |
| [L60](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L60) | `KNIGHT_ATT` | Retain in current layer; preserve representation and documented semantics. |
| [L91](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L91) | `KING_ATT` | Retain in current layer; preserve representation and documented semantics. |
| [L118](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L118) | `PAWN_ATT` | Retain in current layer; preserve representation and documented semantics. |
| [L159](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L159) | `BETWEEN` | Retain in current layer; preserve representation and documented semantics. |
| [L199](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/bitboard.rs#L199) | `LINE` | Retain in current layer; preserve representation and documented semantics. |

## src/board.rs

| Source | Item | Disposition |
|---|---|---|
| [L10](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L10) | `board` | Retain in current layer; preserve representation and documented semantics. |
| [L20](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L20) | `MAX_MOVES` | One authoritative bound/table. Preserve useful public aliases only with documented meaning. |
| [L28](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L28) | `CASTLE_PATH` | One authoritative bound/table. Preserve useful public aliases only with documented meaning. |
| [L100](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L100) | `Undo` | Retain in current layer; preserve representation and documented semantics. |
| [L126](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L126) | `IllegalMove` | Retain in current layer; preserve representation and documented semantics. |
| [L128](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L128) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L129](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L129) | `IllegalMove as Display::fmt` | Retain in current layer; preserve representation and documented semantics. |
| [L151](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L151) | `Board` | Retain in current layer; preserve representation and documented semantics. |
| [L201](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L201) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L202](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L202) | `Board as PartialEq::eq` | Retain in current layer; preserve representation and documented semantics. |
| [L226](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L226) | `BOARD_SIZE` | Retain in current layer; preserve representation and documented semantics. |
| [L230](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L230) | `Board96Error` | Retain in current layer; preserve representation and documented semantics. |
| [L230](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L230) | `Board96Fields` | Retain in current layer; preserve representation and documented semantics. |
| [L230](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L230) | `BOARD96_SIZE` | Retain in current layer; preserve representation and documented semantics. |
| [L230](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L230) | `BOARD96_VERSION` | Retain in current layer; preserve representation and documented semantics. |
| [L232](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L232) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L234](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L234) | `Board::empty` | Retain in current layer; preserve representation and documented semantics. |
| [L259](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L259) | `Board::is_chess960` | Retain in current layer; preserve representation and documented semantics. |
| [L270](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L270) | `Board::startpos` | Retain in current layer; preserve representation and documented semantics. |
| [L360](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L360) | `Board::turn` | Retain in current layer; preserve representation and documented semantics. |
| [L368](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L368) | `Board::occ_color` | Retain in current layer; preserve representation and documented semantics. |
| [L375](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L375) | `Board::occupied` | Retain in current layer; preserve representation and documented semantics. |
| [L381](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L381) | `Board::piece_bb` | Retain in current layer; preserve representation and documented semantics. |
| [L437](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L437) | `Board::piece_at` | Retain in current layer; preserve representation and documented semantics. |
| [L628](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L628) | `Board::king_square` | Retain in current layer; preserve representation and documented semantics. |
| [L634](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L634) | `Board::castling_rights` | Retain in current layer; preserve representation and documented semantics. |
| [L641](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L641) | `Board::castling_rook_square` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L647](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L647) | `Board::en_passant` | Retain in current layer; preserve representation and documented semantics. |
| [L659](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L659) | `Board::legal_en_passant` | Retain in current layer; preserve representation and documented semantics. |
| [L674](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L674) | `Board::halfmove_clock` | Retain in current layer; preserve representation and documented semantics. |
| [L680](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L680) | `Board::fullmove_number` | Retain in current layer; preserve representation and documented semantics. |
| [L686](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L686) | `Board::zobrist` | Retain in current layer; preserve representation and documented semantics. |
| [L699](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L699) | `Board::repetition_key` | Retain in current layer; preserve representation and documented semantics. |
| [L714](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L714) | `Board::checkers_bb` | Retain in current layer; preserve representation and documented semantics. |
| [L847](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L847) | `Board::attackers_to` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L972](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L972) | `Board::king_attacked` | Retain in current layer; preserve representation and documented semantics. |
| [L984](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L984) | `Board::in_check` | Retain in current layer; preserve representation and documented semantics. |
| [L997](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L997) | `Board::zobrist_full` | Retain in current layer; preserve representation and documented semantics. |
| [L1062](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1062) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L1066](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1066) | `Board::legal_moves` | Retain in current layer; preserve representation and documented semantics. |
| [L1076](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1076) | `Board::legal_moves_uci_sorted` | Retain in current layer; preserve representation and documented semantics. |
| [L1122](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1122) | `Board::generate_visitor` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L1130](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1130) | `Board::count_legal_moves` | Retain in current layer; preserve representation and documented semantics. |
| [L1142](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1142) | `Board::generate_moves_into` | Retain in current layer; preserve representation and documented semantics. |
| [L1895](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1895) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L1905](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1905) | `Board::pseudo_legal_moves` | Retain in current layer; preserve representation and documented semantics. |
| [L1973](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L1973) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L2539](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2539) | `Board::make_move_unchecked` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2557](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2557) | `Board::make_move_hashed` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2574](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2574) | `Board::make_move_checkered` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2672](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2672) | `Board::make_null_move` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2679](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2679) | `Board::make_null_move_hashed` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2686](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2686) | `Board::make_null_move_checkered` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2699](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2699) | `Board::make_null_move_fast` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2710](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2710) | `Board::unmake_null_move` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2727](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2727) | `Board::make_move_perft` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L2930](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L2930) | `Board::unmake_move_perft` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3054](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3054) | `Board::unmake_move` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3182](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3182) | `Board::play` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3230](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3230) | `Board::make_move_fast` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3387](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3387) | `Board::unmake_move_fast` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3516](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3516) | `Board::play_fast` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3543](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3543) | `Board::play_hashed` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3569](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3569) | `Board::play_checkered` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3595](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3595) | `Board::is_legal` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3699](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3699) | `Board::square_attacked` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L3711](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3711) | `Board::is_pseudo_legal` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L3828](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3828) | `Board::perft` | Retain in current layer; preserve representation and documented semantics. |
| [L3862](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3862) | `Board::visit_perft_leaves` | Retain in current layer; preserve representation and documented semantics. |
| [L3895](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3895) | `Board::perft_reuse` | Benchmark/research surface. Establish a caller or distinct contract before stabilization. |
| [L3932](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board.rs#L3932) | `Board::perft_visitor` | Benchmark/research surface. Establish a caller or distinct contract before stabilization. |

## src/board96.rs

| Source | Item | Disposition |
|---|---|---|
| [L7](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L7) | `BOARD96_VERSION` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L8](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L8) | `BOARD96_SIZE` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L11](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L11) | `Board96Error` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L12](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L12) | `Board96Error::Length` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L13](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L13) | `Board96Error::Reserved` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L14) | `Board96Error::Turn` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L15](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L15) | `Board96Error::Masks` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L16](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L16) | `Board96Error::Kings` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L17) | `Board96Error::Pawns` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L18](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L18) | `Board96Error::Castling` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L19](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L19) | `Board96Error::EnPassant` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L20](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L20) | `Board96Error::Clocks` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L21](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L21) | `Board96Error::Variant` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L22](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L22) | `Board96Error::Checkers` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L23](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L23) | `Board96Error::Hash` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L25](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L25) | `impl` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L26](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L26) | `Board96Error as Display::fmt` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L54](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L54) | `Board96Fields` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L55](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L55) | `Board96Fields::roles` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L56](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L56) | `Board96Fields::colors` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L57](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L57) | `Board96Fields::kings` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L58](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L58) | `Board96Fields::castling_rooks` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L59](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L59) | `Board96Fields::turn` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L60](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L60) | `Board96Fields::rights` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L61](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L61) | `Board96Fields::ep` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L62](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L62) | `Board96Fields::halfmove` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L63](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L63) | `Board96Fields::fullmove` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L64](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L64) | `Board96Fields::chess960` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L67](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L67) | `impl` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L75](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L75) | `super::Board::with_variant` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L83](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L83) | `super::Board::variant` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L181](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L181) | `super::Board::refresh_caches` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L195](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L195) | `super::Board::from_board96_fields` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L227](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L227) | `super::Board::encode_board96_into` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L257](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L257) | `super::Board::to_board96` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |
| [L265](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/board96.rs#L265) | `super::Board::from_board96` | Keep checked wire boundary. Preserve canonical bytes and explicit variant, reject malformed fields before exposing Board. |

## src/database.rs

| Source | Item | Disposition |
|---|---|---|
| [L1](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L1) | `database` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L23](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L23) | `CodecError` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L24) | `CodecError::ply` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L25](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L25) | `CodecError::token` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L28](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L28) | `impl` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L29](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L29) | `CodecError as Display::fmt` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L51](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L51) | `parse_movetext_to_moves2` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L158](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L158) | `moves2_to_san_movetext` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L206](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L206) | `replay_moves2_hashes` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L224](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L224) | `replay_movetext_hashes` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L238](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L238) | `MoveStats` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L240](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L240) | `MoveStats::count` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L242](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L242) | `MoveStats::sample_game` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L243](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L243) | `MoveStats::sample_ply` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |
| [L266](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/database.rs#L266) | `position_stats` | Retain convenience entry, add typed starts and specify error/partial-prefix and ownership contracts. |

## src/fen.rs

| Source | Item | Disposition |
|---|---|---|
| [L9](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L9) | `fen` | Retain in current layer; preserve representation and documented semantics. |
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L14) | `FenError` | Retain in current layer; preserve representation and documented semantics. |
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L14) | `FenError::0` | Retain in current layer; preserve representation and documented semantics. |
| [L16](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L16) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L17) | `FenError as Display::fmt` | Retain in current layer; preserve representation and documented semantics. |
| [L57](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L57) | `parse_fen` | Define construction tier and enforce active-right and EP invariants at entry. |
| [L66](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L66) | `parse_fen_with_variant` | Define construction tier and enforce active-right and EP invariants at entry. |
| [L75](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L75) | `parse_fen_allow_illegal` | Define construction tier and enforce active-right and EP invariants at entry. |
| [L326](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L326) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L329](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/fen.rs#L329) | `crate::board::Board::to_fen` | Retain in current layer; preserve representation and documented semantics. |

## src/geometry.rs

| Source | Item | Disposition |
|---|---|---|
| [L1](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L1) | `geometry` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L9](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L9) | `ROLES` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L21](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L21) | `attacks_from` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L34](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L34) | `geometric_attackers` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L41](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L41) | `attackers_with_occupancy` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L46](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L46) | `attacker_counts` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L51](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L51) | `defenders` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L60](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L60) | `legal_capture_origins` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L88](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L88) | `between` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L92](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L92) | `line` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L97](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L97) | `absolute_pins` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L115](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L115) | `xray_from` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L121](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L121) | `xray_attackers` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L129](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L129) | `LineRelation` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L130](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L130) | `LineRelation::slider` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L131](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L131) | `LineRelation::blocker` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L132](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L132) | `LineRelation::target` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L137](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L137) | `single_blocker_lines` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L169](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L169) | `newly_uncovered_attackers` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L185](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/geometry.rs#L185) | `newly_uncovered_checkers` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |

## src/lib.rs

| Source | Item | Disposition |
|---|---|---|
| [L6](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L6) | `gigachess` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `Board` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `Board96Error` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `Board96Fields` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `IllegalMove` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `Undo` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `BOARD96_SIZE` | Retain in current layer; preserve representation and documented semantics. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L24) | `BOARD96_VERSION` | Retain in current layer; preserve representation and documented semantics. |
| [L27](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L27) | `Move` | Retain in current layer; preserve representation and documented semantics. |
| [L28](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L28) | `ReachSignature` | Retain in current layer; preserve representation and documented semantics. |
| [L29](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L29) | `replay_moves2_trusted` | Retain in current layer; preserve representation and documented semantics. |
| [L29](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L29) | `Flow` | Retain in current layer; preserve representation and documented semantics. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L30) | `Color` | Retain in current layer; preserve representation and documented semantics. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L30) | `Piece` | Retain in current layer; preserve representation and documented semantics. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L30) | `Role` | Retain in current layer; preserve representation and documented semantics. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L30) | `Square` | Retain in current layer; preserve representation and documented semantics. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/lib.rs#L30) | `Variant` | Retain in current layer; preserve representation and documented semantics. |

## src/move_event.rs

| Source | Item | Disposition |
|---|---|---|
| [L1](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L1) | `move_event` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L7](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L7) | `CapturedPiece` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L8](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L8) | `CapturedPiece::square` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L9](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L9) | `CapturedPiece::piece` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L14) | `RookMove` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L15](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L15) | `RookMove::from` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L16](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L16) | `RookMove::to` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L20](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L20) | `MoveAction` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L22](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L22) | `MoveAction::Null` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L23](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L23) | `MoveAction::Piece` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L24) | `Piece::mover` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L25](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L25) | `Piece::from` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L27](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L27) | `Piece::to` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L29](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L29) | `Piece::resulting_role` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L30) | `Piece::captured` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L31](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L31) | `Piece::castle_rook` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L37](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L37) | `MoveEvent` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L38](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L38) | `MoveEvent::side` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L40](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L40) | `MoveEvent::encoded` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L41](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L41) | `MoveEvent::action` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L80](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L80) | `impl` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L82](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L82) | `MoveEvent::legal` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L92](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L92) | `MoveEvent::pseudo_legal` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L103](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/move_event.rs#L103) | `MoveEvent::from_validated` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |

## src/movegen.rs

| Source | Item | Disposition |
|---|---|---|
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L14) | `movegen` | Retain in current layer; preserve representation and documented semantics. |
| [L20](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L20) | `MAX_MOVES` | One authoritative bound/table. Preserve useful public aliases only with documented meaning. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L24) | `MoveSink` | Retain in current layer; preserve representation and documented semantics. |
| [L26](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L26) | `MoveSink::push_targets` | Retain in current layer; preserve representation and documented semantics. |
| [L29](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L29) | `MoveSink::push_pawn_targets_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L31](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L31) | `MoveSink::push_pawn_promotions_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L33](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L33) | `MoveSink::push_one` | Retain in current layer; preserve representation and documented semantics. |
| [L39](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L39) | `MoveSink::push_pawn_batch` | Retain in current layer; preserve representation and documented semantics. |
| [L76](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L76) | `MoveList` | Retain in current layer; preserve representation and documented semantics. |
| [L81](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L81) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L83](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L83) | `MoveList as Default::default` | Retain in current layer; preserve representation and documented semantics. |
| [L88](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L88) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L90](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L90) | `MoveList::new` | Retain in current layer; preserve representation and documented semantics. |
| [L99](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L99) | `MoveList::clear` | Retain in current layer; preserve representation and documented semantics. |
| [L105](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L105) | `MoveList::into_arrayvec` | Retain in current layer; preserve representation and documented semantics. |
| [L120](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L120) | `MoveList::as_slice` | Retain in current layer; preserve representation and documented semantics. |
| [L125](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L125) | `MoveList::len` | Retain in current layer; preserve representation and documented semantics. |
| [L130](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L130) | `MoveList::is_empty` | Retain in current layer; preserve representation and documented semantics. |
| [L135](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L135) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L137](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L137) | `MoveList as MoveSink::push_targets` | Retain in current layer; preserve representation and documented semantics. |
| [L148](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L148) | `MoveList as MoveSink::push_pawn_targets_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L160](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L160) | `MoveList as MoveSink::push_pawn_promotions_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L175](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L175) | `MoveList as MoveSink::push_one` | Retain in current layer; preserve representation and documented semantics. |
| [L223](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L223) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L225](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L225) | `arrayvec::ArrayVec as MoveSink::push_targets` | Retain in current layer; preserve representation and documented semantics. |
| [L230](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L230) | `arrayvec::ArrayVec as MoveSink::push_pawn_targets_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L237](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L237) | `arrayvec::ArrayVec as MoveSink::push_pawn_promotions_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L254](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L254) | `arrayvec::ArrayVec as MoveSink::push_one` | Retain in current layer; preserve representation and documented semantics. |
| [L263](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L263) | `MoveCounter` | Retain in current layer; preserve representation and documented semantics. |
| [L264](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L264) | `MoveCounter::count` | Retain in current layer; preserve representation and documented semantics. |
| [L267](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L267) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L269](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L269) | `MoveCounter::new` | Retain in current layer; preserve representation and documented semantics. |
| [L274](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L274) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L276](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L276) | `MoveCounter as MoveSink::push_pawn_batch` | Retain in current layer; preserve representation and documented semantics. |
| [L303](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L303) | `MoveCounter as MoveSink::push_targets` | Retain in current layer; preserve representation and documented semantics. |
| [L308](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L308) | `MoveCounter as MoveSink::push_pawn_targets_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L313](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L313) | `MoveCounter as MoveSink::push_pawn_promotions_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L318](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L318) | `MoveCounter as MoveSink::push_one` | Retain in current layer; preserve representation and documented semantics. |
| [L332](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L332) | `MoveVisitor` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L334](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L334) | `MoveVisitor::visit_targets` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L337](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L337) | `MoveVisitor::visit_pawn_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L339](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L339) | `MoveVisitor::visit_promotion_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L341](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L341) | `MoveVisitor::visit_one` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L347](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L347) | `VisitorAdapter` | Benchmark/research surface. Establish a caller or distinct contract before stabilization. |
| [L347](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L347) | `VisitorAdapter::0` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L349](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L349) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L351](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L351) | `VisitorAdapter::new` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L356](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L356) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L358](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L358) | `VisitorAdapter as MoveSink::push_targets` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L362](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L362) | `VisitorAdapter as MoveSink::push_pawn_targets_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L366](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L366) | `VisitorAdapter as MoveSink::push_pawn_promotions_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L370](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L370) | `VisitorAdapter as MoveSink::push_one` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L378](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L378) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L380](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L380) | `push_targets` | Retain in current layer; preserve representation and documented semantics. |
| [L384](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L384) | `push_pawn_targets_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L388](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L388) | `push_pawn_promotions_offset` | Retain in current layer; preserve representation and documented semantics. |
| [L392](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L392) | `push_one` | Retain in current layer; preserve representation and documented semantics. |
| [L402](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L402) | `CountingVisitor` | Benchmark/research surface. Establish a caller or distinct contract before stabilization. |
| [L403](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L403) | `CountingVisitor::count` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L406](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L406) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L408](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L408) | `CountingVisitor::new` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L413](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L413) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L415](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L415) | `CountingVisitor as MoveVisitor::visit_targets` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L420](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L420) | `CountingVisitor as MoveVisitor::visit_pawn_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L425](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L425) | `CountingVisitor as MoveVisitor::visit_promotion_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L430](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L430) | `CountingVisitor as MoveVisitor::visit_one` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L438](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L438) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L440](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L440) | `visit_targets` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L444](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L444) | `visit_pawn_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L448](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L448) | `visit_promotion_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L452](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L452) | `visit_one` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L459](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L459) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L461](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L461) | `MoveList as MoveVisitor::visit_targets` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L465](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L465) | `MoveList as MoveVisitor::visit_pawn_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L469](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L469) | `MoveList as MoveVisitor::visit_promotion_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L473](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L473) | `MoveList as MoveVisitor::visit_one` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L480](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L480) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L482](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L482) | `MoveCounter as MoveVisitor::visit_targets` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L486](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L486) | `MoveCounter as MoveVisitor::visit_pawn_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L490](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L490) | `MoveCounter as MoveVisitor::visit_promotion_offset` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L494](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L494) | `MoveCounter as MoveVisitor::visit_one` | Evaluate adapter consolidation. Preserve grouped targets, offsets and callback cost. |
| [L506](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/movegen.rs#L506) | `compute_pinned_split` | Retain in current layer; preserve representation and documented semantics. |

## src/moves.rs

| Source | Item | Disposition |
|---|---|---|
| [L7](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L7) | `moves` | Retain in current layer; preserve representation and documented semantics. |
| [L12](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L12) | `Move` | Retain in current layer; preserve representation and documented semantics. |
| [L12](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L12) | `Move::0` | Retain in current layer; preserve representation and documented semantics. |
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L14) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L27](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L27) | `Move::NULL` | Retain in current layer; preserve representation and documented semantics. |
| [L31](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L31) | `Move::is_null` | Retain in current layer; preserve representation and documented semantics. |
| [L37](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L37) | `Move::new` | Retain in current layer; preserve representation and documented semantics. |
| [L47](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L47) | `Move::quiet` | Retain in current layer; preserve representation and documented semantics. |
| [L53](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L53) | `Move::capture` | Retain in current layer; preserve representation and documented semantics. |
| [L59](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L59) | `Move::from` | Retain in current layer; preserve representation and documented semantics. |
| [L65](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L65) | `Move::to` | Retain in current layer; preserve representation and documented semantics. |
| [L71](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L71) | `Move::promotion` | Retain in current layer; preserve representation and documented semantics. |
| [L78](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L78) | `Move::to_uci_string` | Retain in current layer; preserve representation and documented semantics. |
| [L99](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L99) | `Move::word` | Retain in current layer; preserve representation and documented semantics. |
| [L105](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L105) | `Move::from_word` | Retain in current layer; preserve representation and documented semantics. |
| [L110](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L110) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L114](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/moves.rs#L114) | `Move as Display::fmt` | Retain in current layer; preserve representation and documented semantics. |

## src/reach.rs

| Source | Item | Disposition |
|---|---|---|
| [L9](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L9) | `reach` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L20](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L20) | `ReachSignature` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L22](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L22) | `ReachSignature::white_home_pawns` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L24) | `ReachSignature::black_home_pawns` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L26](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L26) | `ReachSignature::white_men` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L28](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L28) | `ReachSignature::black_men` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L30) | `ReachSignature::white_pawns` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L32](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L32) | `ReachSignature::black_pawns` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L34](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L34) | `ReachSignature::white_pieces` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L36](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L36) | `ReachSignature::black_pieces` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L39](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L39) | `impl` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L41](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L41) | `ReachSignature::from_board` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |
| [L83](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/reach.rs#L83) | `ReachSignature::unreachable_from` | Keep conservative negative filter; guarantee no false exclusions for signatures derived from a board. |

## src/replay.rs

| Source | Item | Disposition |
|---|---|---|
| [L12](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L12) | `replay` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L17) | `ReplayOutcome` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L19](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L19) | `ReplayOutcome::hash` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L21](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L21) | `ReplayOutcome::moves_played` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L24) | `impl` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L27](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L27) | `ReplayOutcome::is_legal` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |
| [L34](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L34) | `Flow` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L36](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L36) | `Flow::Continue` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L38](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L38) | `Flow::Break` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L50](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L50) | `replay_moves2_trusted` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L69](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L69) | `replay_moves2_stream` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |
| [L93](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/replay.rs#L93) | `replay_moves2_batch` | Keep callback or owned batch as documented. Preserve initial callback, cancellation and input order. |

## src/san.rs

| Source | Item | Disposition |
|---|---|---|
| [L9](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L9) | `san` | Keep split formatting; distinguish checked inputs from already validated words and require fresh checker cache. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L17) | `San` | Keep split formatting; distinguish checked inputs from already validated words and require fresh checker cache. |
| [L34](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L34) | `move_to_san` | Keep split formatting; distinguish checked inputs from already validated words and require fresh checker cache. |
| [L59](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L59) | `move_to_san_body` | Keep split formatting; distinguish checked inputs from already validated words and require fresh checker cache. |
| [L212](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L212) | `check_mate_suffix` | Keep split formatting; distinguish checked inputs from already validated words and require fresh checker cache. |
| [L255](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L255) | `san_to_move` | Keep split formatting; distinguish checked inputs from already validated words and require fresh checker cache. |
| [L436](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/san.rs#L436) | `play_san` | Keep lane-specific transition or predicate. State exact legality, cache and matching undo requirements. |

## src/see.rs

| Source | Item | Disposition |
|---|---|---|
| [L1](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L1) | `see` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L12](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L12) | `MaterialValues` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L13](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L13) | `MaterialValues::pawn` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L14](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L14) | `MaterialValues::knight` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L15](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L15) | `MaterialValues::bishop` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L16](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L16) | `MaterialValues::rook` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L17](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L17) | `MaterialValues::queen` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L19](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L19) | `impl` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L20](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L20) | `MaterialValues as Default::default` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L30) | `impl` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L31](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L31) | `MaterialValues::value` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L46](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L46) | `ExchangeMode` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L47](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L47) | `ExchangeMode::Legal` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L48](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L48) | `ExchangeMode::Geometric` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L214](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L214) | `evaluate` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L238](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L238) | `evaluate_at_least` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L297](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L297) | `evaluate_square` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |
| [L317](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/see.rs#L317) | `evaluate_square_at_least` | Keep local typed facts. Specify geometry, legal admission and cache prerequisites independently. |

## src/types.rs

| Source | Item | Disposition |
|---|---|---|
| [L5](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L5) | `types` | Retain in current layer; preserve representation and documented semantics. |
| [L6](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L6) | `NO_EP` | Retain in current layer; preserve representation and documented semantics. |
| [L9](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L9) | `CASTLE_WK` | Retain in current layer; preserve representation and documented semantics. |
| [L11](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L11) | `CASTLE_WQ` | Retain in current layer; preserve representation and documented semantics. |
| [L13](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L13) | `CASTLE_BK` | Retain in current layer; preserve representation and documented semantics. |
| [L15](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L15) | `CASTLE_BQ` | Retain in current layer; preserve representation and documented semantics. |
| [L21](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L21) | `castle_right_bit` | Retain in current layer; preserve representation and documented semantics. |
| [L28](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L28) | `Square` | Retain in current layer; preserve representation and documented semantics. |
| [L30](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L30) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L33](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L33) | `Square::new` | Retain in current layer; preserve representation and documented semantics. |
| [L40](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L40) | `Square::try_new` | Retain in current layer; preserve representation and documented semantics. |
| [L46](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L46) | `Square::from_coords` | Retain in current layer; preserve representation and documented semantics. |
| [L53](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L53) | `Square::index` | Retain in current layer; preserve representation and documented semantics. |
| [L59](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L59) | `Square::file` | Retain in current layer; preserve representation and documented semantics. |
| [L65](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L65) | `Square::rank` | Retain in current layer; preserve representation and documented semantics. |
| [L71](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L71) | `Square::bit` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L76](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L76) | `Square::from_alg` | Retain in current layer; preserve representation and documented semantics. |
| [L90](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L90) | `Square::to_alg` | Retain in current layer; preserve representation and documented semantics. |
| [L95](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L95) | `Square::distance` | Retain in current layer; preserve representation and documented semantics. |
| [L102](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L102) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L103](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L103) | `Square as Display::fmt` | Retain in current layer; preserve representation and documented semantics. |
| [L113](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L113) | `Color` | Retain in current layer; preserve representation and documented semantics. |
| [L114](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L114) | `Color::Black` | Retain in current layer; preserve representation and documented semantics. |
| [L115](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L115) | `Color::White` | Retain in current layer; preserve representation and documented semantics. |
| [L118](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L118) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L121](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L121) | `Color::index` | Retain in current layer; preserve representation and documented semantics. |
| [L127](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L127) | `Color::other` | Retain in current layer; preserve representation and documented semantics. |
| [L136](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L136) | `Color::from_char` | Retain in current layer; preserve representation and documented semantics. |
| [L148](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L148) | `Role` | Retain in current layer; preserve representation and documented semantics. |
| [L149](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L149) | `Role::Pawn` | Retain in current layer; preserve representation and documented semantics. |
| [L150](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L150) | `Role::Knight` | Retain in current layer; preserve representation and documented semantics. |
| [L151](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L151) | `Role::Bishop` | Retain in current layer; preserve representation and documented semantics. |
| [L152](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L152) | `Role::Rook` | Retain in current layer; preserve representation and documented semantics. |
| [L153](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L153) | `Role::Queen` | Retain in current layer; preserve representation and documented semantics. |
| [L154](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L154) | `Role::King` | Retain in current layer; preserve representation and documented semantics. |
| [L157](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L157) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L160](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L160) | `Role::index` | Retain in current layer; preserve representation and documented semantics. |
| [L166](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L166) | `Role::from_promo_bits` | Retain in current layer; preserve representation and documented semantics. |
| [L177](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L177) | `Role::char_upper` | Retain in current layer; preserve representation and documented semantics. |
| [L191](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L191) | `Piece` | Retain in current layer; preserve representation and documented semantics. |
| [L192](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L192) | `Piece::color` | Retain in current layer; preserve representation and documented semantics. |
| [L193](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L193) | `Piece::role` | Retain in current layer; preserve representation and documented semantics. |
| [L196](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L196) | `impl` | Retain in current layer; preserve representation and documented semantics. |
| [L199](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L199) | `Piece::new` | Retain in current layer; preserve representation and documented semantics. |
| [L205](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L205) | `Piece::code` | Retain in current layer; preserve representation and documented semantics. |
| [L210](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L210) | `Piece::from_code` | Retain in current layer; preserve representation and documented semantics. |
| [L234](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L234) | `FILE_BB` | Retain in current layer; preserve representation and documented semantics. |
| [L249](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L249) | `RANK_BB` | Retain in current layer; preserve representation and documented semantics. |
| [L319](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L319) | `Variant` | Retain in current layer; preserve representation and documented semantics. |
| [L320](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L320) | `Variant::Standard` | Retain in current layer; preserve representation and documented semantics. |
| [L321](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/types.rs#L321) | `Variant::Chess960` | Retain in current layer; preserve representation and documented semantics. |

## src/zobrist.rs

| Source | Item | Disposition |
|---|---|---|
| [L24](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L24) | `zobrist` | Retain in current layer; preserve representation and documented semantics. |
| [L34](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L34) | `piece_key` | Retain in current layer; preserve representation and documented semantics. |
| [L173](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L173) | `castle_key` | Keep raw inner primitive; type or document index/empty-mask preconditions at public boundary. |
| [L180](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L180) | `ep_key` | Retain in current layer; preserve representation and documented semantics. |
| [L186](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L186) | `turn_key` | Retain in current layer; preserve representation and documented semantics. |
| [L195](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L195) | `CASTLE_KEY_SEED` | Retain in current layer; preserve representation and documented semantics. |
| [L213](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L213) | `CASTLE_FILE_KEYS` | Retain in current layer; preserve representation and documented semantics. |
| [L242](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L242) | `castle_file_key` | Retain in current layer; preserve representation and documented semantics. |
| [L249](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L249) | `castle_keys_xor` | Retain in current layer; preserve representation and documented semantics. |
| [L264](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L264) | `castle_file_keys_xor` | Retain in current layer; preserve representation and documented semantics. |
| [L285](https://github.com/itshak/gigachess-rs/blob/35aa42701070e6fd1204f4983448d0771aa3e2f0/src/zobrist.rs#L285) | `ep_contribution` | Retain in current layer; preserve representation and documented semantics. |

