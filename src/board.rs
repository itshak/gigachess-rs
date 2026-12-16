// Board representation, make/unmake move, and fully-legal move generation
// with check and pin masking (zero heap allocations in the movegen loop).
//
// Six role planes intersect two color occupancies. The full transition
// maintains the incremental position hash and checker mask.
//
// SPDX-License-Identifier: MIT

use crate::attacks;
use crate::bitboard::{bit, lsb, pop_lsb, popcount, BETWEEN, KING_ATT, KNIGHT_ATT, PAWN_ATT};
use crate::movegen::{MoveCounter, MoveSink};
use crate::moves::Move;

use crate::types::{Color, Piece, Role, Square, NO_EP};
use crate::zobrist;
use arrayvec::ArrayVec;

/// Maximum legal moves in any position (hard bound for the stack buffer).
pub use crate::movegen::MAX_MOVES;

/// Mailbox sentinel: empty square.
const EMPTY: u8 = u8::MAX;

/// Precomputed Chess960 castling path clearance bitmasks on rank 0.
/// Indexed by `[king_file][rook_file]`. To test clearance on `rank`:
/// `(self.occupied() & (CASTLE_PATH[kf][rf] << (rank * 8))) == 0`.
pub const CASTLE_PATH: [[u64; 8]; 8] = compute_castle_path();

const fn compute_castle_path() -> [[u64; 8]; 8] {
    let mut table = [[0u64; 8]; 8];
    let mut kf = 0usize;
    while kf < 8 {
        let mut rf = 0usize;
        while rf < 8 {
            if kf != rf {
                let kingside = rf > kf;
                let target_k = if kingside { 6usize } else { 2usize };
                let target_r = if kingside { 5usize } else { 3usize };

                let mut mask = 0u64;

                // Between king and rook
                let (min_kr, max_kr) = if kf < rf { (kf, rf) } else { (rf, kf) };
                let mut f = min_kr + 1;
                while f < max_kr {
                    mask |= 1u64 << f;
                    f += 1;
                }

                // Between king and target_k
                let (min_kt, max_kt) = if kf < target_k {
                    (kf, target_k)
                } else {
                    (target_k, kf)
                };
                let mut f = min_kt + 1;
                while f < max_kt {
                    mask |= 1u64 << f;
                    f += 1;
                }

                // Between rook and target_r
                let (min_rt, max_rt) = if rf < target_r {
                    (rf, target_r)
                } else {
                    (target_r, rf)
                };
                let mut f = min_rt + 1;
                while f < max_rt {
                    mask |= 1u64 << f;
                    f += 1;
                }

                // Target squares
                mask |= 1u64 << target_k;
                mask |= 1u64 << target_r;

                // Exclude starting king and rook squares
                mask &= !(1u64 << kf);
                mask &= !(1u64 << rf);

                table[kf][rf] = mask;
            }
            rf += 1;
        }
        kf += 1;
    }
    table
}

/// Information required to undo a move.
///
/// `prev_checkers` caches the `checkers` bitboard before the move so
/// `in_check()` is `checkers != 0` without an `attackers_to` scan (0.32ns,
/// D3). `hash` is the previous Polyglot zobrist key (`prev_zobrist`) for
/// O(1) `hash()` load (0.34ns). The layout mirrors `ultrachess/position.rs:42`
/// (`Undo { prev_checkers, prev_zobrist, ... }`) with MIT attribution.
#[derive(Copy, Clone, Debug)]
pub struct Undo {
    hash: u64,
    /// Bitboard of checkers before the move (attackers to the mover's king).
    /// Restored on `unmake` so `in_check()==checkers!=0` never recomputes.
    checkers: u64,
    castling: u8,
    ep: u8,
    halfmove: u16,
    fullmove: u16,
    captured: u8,

    /// True when the move was a castling move (king-from → rook-square).
    castled: bool,
}

// The hot mutation only produces these fields. The public wrapper saves
// the old metadata, so inlined callers that discard Undo can elide it.

#[derive(Clone, Copy)]
struct TransitionUndo {
    captured: u8,
    castled: bool,
}

/// Error returned when a move cannot be played.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct IllegalMove;

impl core::fmt::Display for IllegalMove {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "illegal move")
    }
}
impl std::error::Error for IllegalMove {}

/// A chess position: pieces, side to move, castling rights, en-passant
/// square, clocks and the incrementally-maintained Polyglot zobrist hash
/// plus the cached `checkers` bitboard for branch-free `in_check()` (D3).
///
/// `Board` is plain data and [`Copy`]: copying it yields a bit-for-bit
/// snapshot suitable for engine search stacks (ADR-003, decision D6).
/// `checkers` is the set of enemy pieces giving check to the side to move
/// (`in_check()==checkers!=0` → 0.32ns, `ultrachess/position.rs:42` with MIT
/// attribution). `hash` is the incrementally-maintained Polyglot key (0.34ns
/// load). `history_hashes` is deliberately kept outside `Board` to preserve
/// `Copy` (core spec `Board SHALL Be Copy`); perft uses the slim path that
/// skips `zobrist`/`halfmove` maintenance (`position.rs:389` `Safe only for perft`).
#[derive(Copy, Clone, Debug)]
#[repr(C)]
#[repr(align(32))]

pub struct Board {
    // occupancy per color

    // [color_index][role_index]
    roles: [u64; 6], // role bitboards intersected with color occupancy

    // Overlapping diagonal and orthogonal slider planes: a queen is
    // the intersection, bishop/rook are the respective differences.

    // Role codes: P=000,N=001,B=010,R=100,Q=110,K=101.
    // Occupancy distinguishes a pawn (zero code) from an empty square.

    // N, B|Q, R|Q, K. Pawns are the occupied complement.
    occ: [u64; 2], // occupancy per color
    // Same 96-byte state, alternate cache/metadata order. With the
    // common six-role layout, the first two cache lines hold all
    // role and occupancy data; the final 32 bytes hold both caches
    // followed by metadata. No compressed fields or extra decoding.
    king_sq: [u8; 2],
    /// Rook square backing each castling right (bit 0..3 = WK, WQ, BK, BQ).
    /// Chess960: arbitrary back-rank squares; standard: h1/a1/h8/a8.
    castle_rook_sq: [u8; 4],

    turn: Color,

    castling: u8,

    ep: u8,

    halfmove: u16,

    fullmove: u16,
    /// `true` if Chess960 (king not e1/e8 or rook not a/h) — early gate
    /// for `standard` `ultrachess` parity (`25ns` vs `78ns`).
    is_chess960: bool,

    hash: u64,
    /// Cached checkers: enemy attackers to `king_sq[turn]`. `in_check()` is
    /// `checkers != 0` without scan (ultrachess D3, 0.32ns both states).
    checkers: u64,
    // Close-gap D3 (task 4.1): `mailbox: [u8;64]` removed — `piece_at` scans
    // the 12 bitboards (`piece_code_at`); `castle_mask: [u8;64]` removed —
    // rights-clearing is derived from `castle_rook_sq[4]` + the mover's role
    // (`castle_rights_after`); `occupied` removed — `occ[0] | occ[1]` (1 OR).
    // Layout shrinks toward the 128B `Copy` target while keeping Chess960
    // `rook_sq[4]` and `hash`/`checkers` for SAN/search.
}

// Equality is logical board state, including clocks and explicit ruleset,
// not a comparison of derived caches. Repetition equivalence is separate.
impl PartialEq for Board {
    fn eq(&self, other: &Self) -> bool {
        self.roles == other.roles
            && self.occ == other.occ
            && self.king_sq == other.king_sq
            && self.turn == other.turn
            && self.castling == other.castling
            && self.ep == other.ep
            && self.halfmove == other.halfmove
            && self.fullmove == other.fullmove
            && self.is_chess960 == other.is_chess960
            && (0..4).all(|i| {
                self.castling & (1 << i) == 0 || self.castle_rook_sq[i] == other.castle_rook_sq[i]
            })
    }
}
impl Eq for Board {}

// Each color's raw rook metadata is either one/two absent-zero
// coordinates, or two ordered nonzero squares on the same rank.
// There are fewer than 512 such pairs including permissive FEN ranks.
// Encode both pairs in 18 bits, with the high two bits in state[7:6].
// The low six state bits retain their original meaning.

/// Board size in bytes (compact `Copy` layout, close-gap D3).
pub const BOARD_SIZE: usize = core::mem::size_of::<Board>();

#[path = "board96.rs"]
mod board96;
pub use board96::{Board96Error, Board96Fields, BOARD96_SIZE, BOARD96_VERSION};

impl Board {
    /// Empty board with White to move.
    pub fn empty() -> Board {
        Board {
            roles: [0; 6],

            occ: [0; 2],

            turn: Color::White,

            castling: 0,

            castle_rook_sq: [0; 4],

            ep: NO_EP,
            halfmove: 0,
            fullmove: 1,
            hash: 0,
            checkers: 0,

            king_sq: [0; 2],

            is_chess960: false,
        }
    }

    #[inline(always)]
    pub fn is_chess960(&self) -> bool {
        {
            self.is_chess960
        }
    }

    /// The standard chess starting position.
    ///
    /// All state is a private immutable template copied by value. No FEN
    /// parsing, attack-table initialization or mutable shared state.
    #[inline]
    pub const fn startpos() -> Board {
        Board {
            hash: 0x463b_9618_1691_fc9c, // canonical Polyglot startpos vector
            checkers: 0,

            roles: [
                0xff00 | (0xff << 48),
                0x42 | (0x42 << 56),
                0x24 | (0x24 << 56),
                0x81 | (0x81 << 56),
                0x08 | (0x08 << 56),
                0x10 | (0x10 << 56),
            ],

            occ: [0xffff << 48, 0xffff],

            king_sq: [60, 4],

            castle_rook_sq: [7, 0, 63, 56],

            turn: Color::White,

            castling: 0b1111,

            ep: NO_EP,
            halfmove: 0,
            fullmove: 1,

            is_chess960: false,
        }
    }

    #[inline(always)]
    fn rights_raw(&self) -> u8 {
        {
            self.castling
        }
    }
    #[inline(always)]
    fn set_castling(&mut self, rights: u8) {
        {
            self.castling = rights;
        }
    }
    #[inline(always)]
    fn set_turn(&mut self, side: Color) {
        {
            self.turn = side;
        }
    }
    #[inline(always)]
    fn set_960(&mut self, variant: bool) {
        {
            self.is_chess960 = variant;
        }
    }
    #[inline(always)]
    fn rook_index(&self, i: usize) -> u8 {
        {
            self.castle_rook_sq[i]
        }
    }
    #[inline(always)]
    fn rook_squares(&self) -> [u8; 4] {
        {
            self.castle_rook_sq
        }
    }
    #[inline(always)]
    fn set_rook_squares(&mut self, squares: [u8; 4]) {
        {
            self.castle_rook_sq = squares;
        }
    }
    #[inline(always)]
    fn king_index(&self, i: usize) -> u8 {
        {
            self.king_sq[i]
        }
    }
    #[inline(always)]
    fn set_king_index(&mut self, i: usize, sq: u8) {
        {
            self.king_sq[i] = sq;
        }
    }
    // -- accessors ----------------------------------------------------------

    /// Side to move.
    #[inline(always)]
    pub fn turn(&self) -> Color {
        {
            self.turn
        }
    }

    /// Bitboard of all squares occupied by `color`.
    #[inline(always)]
    pub fn occ_color(&self, color: Color) -> u64 {
        self.occ[color.index()]
    }

    /// Bitboard of every occupied square (`occ[0] | occ[1]` — derived, 1 OR,
    /// close-gap D3 task 4.1).
    #[inline(always)]
    pub fn occupied(&self) -> u64 {
        self.occ[0] | self.occ[1]
    }

    // SEE needs both complete bitplanes, not twelve color/role intersections.
    // Board mutation maintains the role planes and color occupancies together.
    #[inline(always)]
    pub(crate) fn exchange_bitplanes(&self) -> ([u64; 6], [u64; 2]) {
        (self.roles, self.occ)
    }

    /// Bitboard of all pieces of `role` belonging to `color`.
    #[inline(always)]
    pub fn piece_bb(&self, color: Color, role: Role) -> u64 {
        self.bb(color.index(), role.index())
    }

    #[inline(always)]
    fn bb(&self, color: usize, role: usize) -> u64 {
        {
            self.roles[role] & self.occ[color]
        }
    }
    #[inline(always)]
    fn diagonal_sliders(&self, color: usize) -> u64 {
        {
            self.bb(color, Role::Bishop.index()) | self.bb(color, Role::Queen.index())
        }
    }
    #[inline(always)]
    fn orthogonal_sliders(&self, color: usize) -> u64 {
        {
            self.bb(color, Role::Rook.index()) | self.bb(color, Role::Queen.index())
        }
    }

    #[inline(always)]
    fn bb_mut(&mut self, color: usize, role: usize) -> &mut u64 {
        {
            let _ = color;

            {
                &mut self.roles[role]
            }
        }
    }

    #[inline(always)]
    fn bb_add(&mut self, color: usize, role: usize, mask: u64) {
        {
            *self.bb_mut(color, role) |= mask;
        }
    }
    #[inline(always)]
    fn bb_remove(&mut self, color: usize, role: usize, mask: u64) {
        {
            *self.bb_mut(color, role) &= !mask;
        }
    }

    #[inline(always)]
    fn bb_toggle(&mut self, color: usize, role: usize, mask: u64) {
        {
            *self.bb_mut(color, role) ^= mask;
        }
    }

    /// Piece standing on `sq`, if any.
    #[inline(always)]
    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        Piece::from_code(self.piece_code_at(sq.index() as u8))
    }

    /// Piece code on `sq` (0..11) or [`EMPTY`] — scans at most 6 bitboards
    /// after checking which color occupies the square (close-gap D3: mailbox
    /// removed). Empty = 2 tests, occupied = 2 + ≤6 tests (vs 12 previously).
    #[inline(always)]
    pub(crate) fn piece_code_at(&self, sq: u8) -> u8 {
        #[allow(unreachable_code)]
        let b = bit(sq);
        let occ0 = self.occ[0] & b;
        let occ1 = self.occ[1] & b;
        if occ0 == 0 && occ1 == 0 {
            return EMPTY;
        }

        {
            #[allow(unreachable_code)]
            if occ0 != 0 {
                // Black piece — scan Black's 6 bitboards (unrolled).

                let col = &self.roles;
                if col[0] & b != 0 {
                    return 0;
                }
                if col[1] & b != 0 {
                    return 1;
                }
                if col[2] & b != 0 {
                    return 2;
                }
                if col[3] & b != 0 {
                    return 3;
                }
                if col[4] & b != 0 {
                    return 4;
                }
                debug_assert!(self.bb(0, 5) & b != 0);
                5
            } else {
                // White piece — scan White's 6 bitboards.

                let col = &self.roles;
                if col[0] & b != 0 {
                    return 6;
                }
                if col[1] & b != 0 {
                    return 7;
                }
                if col[2] & b != 0 {
                    return 8;
                }
                if col[3] & b != 0 {
                    return 9;
                }
                if col[4] & b != 0 {
                    return 10;
                }
                debug_assert!(self.bb(1, 5) & b != 0);
                11
            }
        }
    }

    #[inline(always)]
    fn role_at_occupied(&self, sq: u8, color: Color) -> u8 {
        let b = bit(sq);
        debug_assert_ne!(self.occ[color.index()] & b, 0);

        {
            #[allow(unreachable_code)]
            let col = &self.roles;

            if col[0] & b != 0 {
                0
            } else if col[1] & b != 0 {
                1
            } else if col[2] & b != 0 {
                2
            } else if col[3] & b != 0 {
                3
            } else if col[4] & b != 0 {
                4
            } else {
                5
            }
        }
    }

    /// Fast piece lookup for a square known to hold `color`'s piece (or empty).
    /// Scans only 6 bitboards of that color — 2× faster than `piece_code_at`
    /// for the `from` square and castling rook squares (hot make/unmake path).
    #[inline(always)]
    pub(crate) fn piece_code_at_color(&self, sq: u8, color: Color) -> u8 {
        #[allow(unreachable_code)]
        let b = bit(sq);
        if self.occ[color.index()] & b == 0 {
            return EMPTY;
        }

        {
            let col = &self.roles;
            // Unrolled 6 checks — branch predictor friendly, no loop overhead.

            #[allow(unreachable_code)]
            if col[0] & b != 0 {
                return (color as u8) * 6;
            }

            #[allow(unreachable_code)]
            if col[1] & b != 0 {
                return (color as u8) * 6 + 1;
            }
            if col[2] & b != 0 {
                return (color as u8) * 6 + 2;
            }
            if col[3] & b != 0 {
                return (color as u8) * 6 + 3;
            }
            if col[4] & b != 0 {
                return (color as u8) * 6 + 4;
            }
            debug_assert!(self.bb(color.index(), 5) & b != 0);
            (color as u8) * 6 + 5
        }
    }

    /// Captured pawn on `sq` is always an opponent pawn — single bit test
    /// (avoids 6-way scan). Returns pawn code or EMPTY.
    #[inline(always)]
    pub(crate) fn pawn_code_at(&self, sq: u8, color: Color) -> u8 {
        let b = bit(sq);
        if self.bb(color.index(), Role::Pawn.index()) & b != 0 {
            (color as u8) * 6
        } else {
            EMPTY
        }
    }

    /// Rights that survive a move of `role`/`us` from `from` to `to`,
    /// derived from [`Board::castle_rook_sq`] and the mover's role.
    /// Standard fast path uses `CASTLE_CLEAR_STD` table (like `ultrachess`
    /// `CASTLING_CLEAR`, 2 loads vs 8 compares). Chess960 falls back to the
    /// `rook_sq[4]` scan (rare, `is_chess960==true` only).
    #[inline(always)]
    fn castle_rights_after(&self, role: u8, us: Color, from: u8, to: u8) -> u8 {
        if cfg!(any()) && self.rights_raw() == 0 {
            return 0;
        }
        if !self.is_chess960() {
            // Standard: `E1` clears both white, `A1`/`H1` clear one, same for 8th.
            const CASTLE_CLEAR_STD: [u8; 64] = {
                let mut t = [0u8; 64];
                t[0] = 1 << 1; // A1 WQ
                t[7] = 1 << 0; // H1 WK
                t[4] = (1 << 0) | (1 << 1); // E1 both
                t[56] = 1 << 3; // A8 BQ
                t[63] = 1 << 2; // H8 BK
                t[60] = (1 << 2) | (1 << 3); // E8 both
                t
            };
            let mut keep = 0x0F;

            let mask = CASTLE_CLEAR_STD[from as usize] | CASTLE_CLEAR_STD[to as usize];
            keep &= !mask;
            if role == Role::King as u8
                && (!cfg!(any()) || from != if us == Color::White { 4 } else { 60 })
            {
                let both = (1u8 << crate::types::castle_right_bit(us, true))
                    | (1u8 << crate::types::castle_right_bit(us, false));
                keep &= !both;
            }
            return keep;
        }
        let mut keep: u8 = 0x0F;
        if role == Role::King as u8 {
            let both = (1u8 << crate::types::castle_right_bit(us, true))
                | (1u8 << crate::types::castle_right_bit(us, false));
            keep &= !both;
        }
        for rb in 0..4usize {
            if self.rook_index(rb) == from || self.rook_index(rb) == to {
                keep &= !(1u8 << rb);
            }
        }
        keep
    }

    /// King square of `color`.
    #[inline(always)]
    pub fn king_square(&self, color: Color) -> Square {
        Square(self.king_index(color.index()))
    }

    /// Castling rights bitmask (bits 0..3 = WK, WQ, BK, BQ).
    #[inline(always)]
    pub fn castling_rights(&self) -> u8 {
        self.rights_raw()
    }

    /// The rook square backing castling right `right_bit` (0..3 = WK, WQ, BK,
    /// BQ). Chess960-aware: standard rights map to files a/h.
    #[inline(always)]
    pub fn castling_rook_square(&self, right_bit: u8) -> Square {
        Square(self.rook_index(right_bit as usize))
    }

    /// En-passant target square, if any.
    #[inline(always)]
    pub fn en_passant(&self) -> Option<Square> {
        if self.ep == NO_EP {
            None
        } else {
            Some(Square(self.ep))
        }
    }

    /// The en-passant target only when the side to move has a legal EP
    /// capture. Unlike Polyglot relevance, this checks king safety, including
    /// discovered checks caused by removing both pawns. No full move generation.
    #[inline]
    pub fn legal_en_passant(&self) -> Option<Square> {
        let target = self.en_passant()?;
        let mut candidates = PAWN_ATT[self.turn().other().index()][target.index()]
            & self.piece_bb(self.turn(), Role::Pawn);
        while candidates != 0 {
            let from = Square(pop_lsb(&mut candidates));
            if self.is_legal(Move::quiet(from, target)) {
                return Some(target);
            }
        }
        None
    }

    /// Halfmove clock (plies since the last pawn move or capture).
    #[inline(always)]
    pub fn halfmove_clock(&self) -> u16 {
        self.halfmove
    }

    /// Fullmove number.
    #[inline(always)]
    pub fn fullmove_number(&self) -> u16 {
        self.fullmove
    }

    /// Incrementally-maintained Polyglot zobrist hash of the position.
    #[inline(always)]
    pub fn zobrist(&self) -> u64 {
        self.hash
    }

    /// FIDE repetition-equivalence key. Unlike Polyglot `zobrist()`, an
    /// en-passant square contributes only if at least one EP capture is LEGAL.
    /// Standard and Chess960 use the same king-to-rook castling representation
    /// and rook-file castling keys as the TypeScript implementation.
    ///
    /// This reads the incrementally maintained hash; after `play_fast` or
    /// perft-only makes, call refresh_caches before reading it. A later incremental make
    /// cannot repair a stale hash.
    /// Hashing for Polyglot opening books remains intentionally unchanged.
    #[inline]
    pub fn repetition_key(&self) -> u64 {
        if !self.ep_relevant(self.ep, self.turn()) {
            return self.hash;
        }
        if self.legal_en_passant().is_some() {
            return self.hash;
        }
        // Polyglot hashes geometrically capturable EP, even when a pin or
        // discovered check makes all such captures illegal for repetition.
        self.hash ^ zobrist::ep_key(Square(self.ep))
    }

    /// Cached checkers bitboard (attackers to the side-to-move king).
    /// `in_check()` is `checkers != 0`; `0.34ns` hash load is `zobrist()`.
    #[inline(always)]
    pub fn checkers_bb(&self) -> u64 {
        self.checkers
    }

    // -- internal piece bookkeeping (hash-aware) ----------------------------

    #[inline(always)]
    fn role_from_index(role: usize) -> Role {
        match role {
            0 => Role::Pawn,
            1 => Role::Knight,
            2 => Role::Bishop,
            3 => Role::Rook,
            4 => Role::Queen,
            _ => Role::King,
        }
    }

    #[inline(always)]
    fn color_from_index(color: usize) -> Color {
        if color == 1 {
            Color::White
        } else {
            Color::Black
        }
    }

    #[inline(always)]
    pub(crate) fn put_piece_no_hash(&mut self, sq: u8, code: u8) {
        let color = (code / 6) as usize;
        let role = (code % 6) as usize;
        let b = bit(sq);
        self.bb_add(color, role, b);
        self.occ[color] |= b;
        if role == Role::King.index() {
            self.set_king_index(color, sq);
        }
    }

    #[inline(always)]
    pub(crate) fn put_piece(&mut self, sq: u8, code: u8) {
        let color = (code / 6) as usize;
        let role = (code % 6) as usize;
        let b = bit(sq);
        self.bb_add(color, role, b);
        self.occ[color] |= b;
        self.hash ^= if cfg!(any()) {
            crate::zobrist::piece_key_indices(color, role, sq)
        } else {
            zobrist::piece_key(
                Self::color_from_index(color),
                Self::role_from_index(role),
                Square(sq),
            )
        };
        if role == Role::King.index() {
            self.set_king_index(color, sq);
        }
    }

    #[inline(always)]
    fn remove_piece(&mut self, sq: u8, code: u8) {
        let color = (code / 6) as usize;
        let role = (code % 6) as usize;
        let b = bit(sq);
        self.bb_remove(color, role, b);
        self.occ[color] &= !b;
        self.hash ^= if cfg!(any()) {
            crate::zobrist::piece_key_indices(color, role, sq)
        } else {
            zobrist::piece_key(
                Self::color_from_index(color),
                Self::role_from_index(role),
                Square(sq),
            )
        };
    }

    #[inline(always)]
    fn move_piece(&mut self, from: u8, to: u8, code: u8) {
        {
            let color = (code / 6) as usize;
            let role = (code % 6) as usize;
            let delta = bit(from) ^ bit(to);
            self.bb_toggle(color, role, delta);
            self.occ[color] ^= delta;
            self.hash ^= zobrist::piece_key(
                Self::color_from_index(color),
                Self::role_from_index(role),
                Square(from),
            ) ^ zobrist::piece_key(
                Self::color_from_index(color),
                Self::role_from_index(role),
                Square(to),
            );
            if role == Role::King.index() {
                self.set_king_index(color, to);
            }
        }
    }

    /// True when a pawn of `side` can pseudo-legally capture on the
    /// en-passant square (Polyglot ep-hash relevance condition).
    #[inline(always)]
    fn ep_relevant(&self, ep: u8, side: Color) -> bool {
        #[allow(unreachable_code)]
        if ep == NO_EP {
            return false;
        }
        PAWN_ATT[side.other().index()][ep as usize] & self.bb(side.index(), Role::Pawn.index()) != 0
    }

    // Keep the geometry for one target king in a contiguous cache-aligned
    // row. The masks occupy one cache line, followed by the between masks.
    // Used only for full ordinary transitions; generic attack queries retain
    // their established implementation.

    // The transition already knows the new mover occupancy and union.
    // Reuse these values instead of reloading both color planes and
    // applying color masks separately to each slider role.

    // Exact post-move checkers from the pre-mutation role planes.
    // A capture cannot remove an attacking piece of the moving color.
    // Clear the source from that color and insert the destination only
    // in the actual moving role. This lets the compiler overlap checker
    // geometry with the independent hash, rights and role stores.

    // Compute the exact post-move attack mask from the old role planes.
    // Ordinary captures keep destination occupied, so only source
    // removal and destination insertion can change slider visibility.
    // No assumption that the opposing king was previously unchecked.

    #[inline(always)]
    pub fn attackers_to(&self, sq: u8, by: Color, occ: u64) -> u64 {
        let own = self.occ[by.index()];
        let k = sq as usize;
        let leapers = (PAWN_ATT[by.other().index()][k] & self.roles[0]
            | KNIGHT_ATT[k] & self.roles[1]
            | KING_ATT[k] & self.roles[5])
            & own;
        let diagonal = self.diagonal_sliders(by.index()) & crate::bitboard::EMPTY_BISHOP_RAYS[k];
        let straight = self.orthogonal_sliders(by.index()) & crate::bitboard::EMPTY_ROOK_RAYS[k];
        let sliders = diagonal | straight;
        if sliders == 0 {
            return leapers;
        }
        // One aligned enemy slider needs only its intervening blockers.
        // Multiple candidates share the arithmetic attack calculation below.
        if sliders.is_power_of_two() {
            let from = sliders.trailing_zeros() as usize;
            return if BETWEEN[k][from] & occ == 0 {
                leapers | sliders
            } else {
                leapers
            };
        }
        let mut result = leapers;
        if diagonal != 0 {
            result |= attacks::hq_bishop(sq, occ) & diagonal;
        }
        if straight != 0 {
            result |= attacks::hq_rook(sq, occ) & straight;
        }
        result
    }

    #[inline(always)]
    fn attacked_except(&self, sq: u8, by: Color, occ: u64, removed: u64) -> bool {
        let ci = by.index();
        let k = sq as usize;
        let allowed = !removed;

        let (b, r) = {
            if ((PAWN_ATT[by.other().index()][k] & self.bb(ci, 0))
                | (KNIGHT_ATT[k] & self.bb(ci, 1))
                | (KING_ATT[k] & self.bb(ci, 5)))
                & allowed
                != 0
            {
                return true;
            }
            (
                self.diagonal_sliders(ci) & crate::bitboard::EMPTY_BISHOP_RAYS[k] & allowed,
                self.orthogonal_sliders(ci) & crate::bitboard::EMPTY_ROOK_RAYS[k] & allowed,
            )
        };

        {
            let mut candidates = b | r;
            while candidates != 0 {
                let a = pop_lsb(&mut candidates);
                if crate::bitboard::between_for_geometry(k, a as usize) & occ == 0 {
                    return true;
                }
            }
            false
        }
    }

    /// True when the king of `color` is attacked (full scan; used by
    /// `king_attacked` callers that need a color-specific check, e.g. `play`
    /// legality after `make_move_unchecked` for the mover).
    #[inline(always)]
    pub fn king_attacked(&self, color: Color) -> bool {
        self.attackers_to(
            self.king_index(color.index()),
            color.other(),
            self.occupied(),
        ) != 0
    }

    /// True when the side to move is in check — branch-free `checkers != 0`
    /// (0.32ns both states, D3). `checkers` is refreshed in `make`/`unmake`
    /// via `attackers_to` (+2ns/make) and restored from `Undo`.
    #[inline(always)]
    pub fn in_check(&self) -> bool {
        self.checkers != 0
    }

    /// XOR-fold of the rook-file castling keys for the given rights bitmask
    /// (ADR-003: keys are per (color, rook file)).
    #[inline(always)]
    fn castle_rights_hash(&self, rights: u8) -> u64 {
        zobrist::castle_file_keys_xor(rights, &self.rook_squares())
    }

    /// Recomputes the Polyglot zobrist hash from scratch (verification aid;
    /// the incremental hash in `self.hash` must always agree with this).
    pub fn zobrist_full(&self) -> u64 {
        let mut h = 0u64;

        {
            #[inline(always)]
            fn fold<const C: usize, const R: usize>(b: &Board) -> u64 {
                let mut bits = b.bb(C, R);

                if R == 0 {
                    return zobrist::pawn_fixed_hash::<C>(bits);
                }
                // Most nonpawn planes contain at most two pieces. Two
                // sentinel lookups avoid per-piece branches; promoted pieces
                // beyond those two still use the exact ordinary loop.
                let mut value = 0;

                if R == 5 {
                    let first = bits.trailing_zeros() as usize;
                    bits &= bits.wrapping_sub(1);
                    value = zobrist::piece_key_optional(C, R, first);
                    while bits != 0 {
                        value ^= zobrist::piece_key_indices(C, R, pop_lsb(&mut bits));
                    }
                    return value;
                }
                if R != 0 {
                    let first = bits.trailing_zeros() as usize;
                    bits &= bits.wrapping_sub(1);
                    let second = bits.trailing_zeros() as usize;
                    bits &= bits.wrapping_sub(1);
                    value = zobrist::piece_key_optional(C, R, first)
                        ^ zobrist::piece_key_optional(C, R, second);
                }
                while bits != 0 {
                    value ^= zobrist::piece_key_indices(C, R, pop_lsb(&mut bits));
                }
                value
            }
            h = fold::<0, 0>(self)
                ^ fold::<0, 1>(self)
                ^ fold::<0, 2>(self)
                ^ fold::<0, 3>(self)
                ^ fold::<0, 4>(self)
                ^ fold::<0, 5>(self)
                ^ fold::<1, 0>(self)
                ^ fold::<1, 1>(self)
                ^ fold::<1, 2>(self)
                ^ fold::<1, 3>(self)
                ^ fold::<1, 4>(self)
                ^ fold::<1, 5>(self);
        }

        h ^= self.castle_rights_hash(self.rights_raw());
        h ^= zobrist::ep_contribution(
            self.ep,
            self.bb(self.turn().index(), Role::Pawn.index()),
            PAWN_ATT[self.turn().other().index()][self.ep as usize & 63],
        );
        if self.turn() == Color::White {
            h ^= zobrist::turn_key();
        }
        h
    }
}

impl Board {
    /// Generates every strictly legal move into a stack-allocated
    /// `ArrayVec<Move, 256>` (zero heap allocations).
    #[inline(always)]
    pub fn legal_moves(&self) -> ArrayVec<Move, MAX_MOVES> {
        let mut out = ArrayVec::new();
        self.generate_moves_cached(&mut out);
        out
    }

    /// Legal UCI moves in lexical order. Standard castling uses king
    /// destinations, Chess960 uses the canonical king-to-rook encoding.
    /// Sort compact numeric keys before allocating output strings.

    pub fn legal_moves_uci_sorted(&self) -> Vec<String> {
        #[inline(always)]
        fn coordinate(s: u8) -> u16 {
            (((s & 7) << 3) | (s >> 3)) as u16
        }
        let mut keys: ArrayVec<u16, MAX_MOVES> = ArrayVec::new();
        let k = self.king_index(self.turn().index());
        for mv in self.legal_moves() {
            let f = mv.from().0;
            let mut t = mv.to().0;
            if !self.is_chess960() && f == k && self.occ[self.turn().index()] & bit(t) != 0 {
                t = (f & 56) | if t > f { 6 } else { 2 };
            }
            let p = match mv.promotion() {
                Some(Role::Bishop) => 1,
                Some(Role::Knight) => 2,
                Some(Role::Queen) => 3,
                Some(Role::Rook) => 4,
                _ => 0,
            };
            keys.push((coordinate(f) << 9) | (coordinate(t) << 3) | p);
        }
        keys.sort_unstable();
        let mut result = Vec::with_capacity(keys.len());
        for key in keys {
            let f = (key >> 9) as u8;
            let t = ((key >> 3) & 63) as u8;
            let p = (key & 7) as usize;
            let bytes = [
                b'a' + (f >> 3),
                b'1' + (f & 7),
                b'a' + (t >> 3),
                b'1' + (t & 7),
                b" bnqr"[p],
            ];
            let len = if p == 0 { 4 } else { 5 };
            // SAFETY: coordinates and promotion bytes are always ASCII.
            result.push(unsafe { String::from_utf8_unchecked(bytes[..len].to_vec()) });
        }
        result
    }

    /// Generic move generation into any [`MoveVisitor`](crate::movegen::MoveVisitor)
    /// (D1: visitor pattern, no `Move` materialisation). Shares the
    /// `generate_moves_into` body verbatim — `compute_pinned_split` + bulk
    /// pawn shifts — through `VisitorAdapter` (monomorphised, `LTO=fat`).
    pub fn generate_visitor<V: crate::movegen::MoveVisitor>(&self, visitor: &mut V) {
        let mut adapter = crate::movegen::VisitorAdapter::new(visitor);
        self.generate_moves_into(&mut adapter);
    }

    /// Alloc-free count of strictly legal moves via [`MoveCounter`] bulk path
    /// (`count+=popcount` without `pop_lsb`) — the `geomean 1.23× vs cozy` win.
    #[inline(always)]
    pub fn count_legal_moves(&self) -> u32 {
        let mut counter = MoveCounter::new();
        self.generate_moves_into(&mut counter);
        counter.count
    }

    /// Generic move generation into any `MoveSink` (D2: `generate_moves_into<S:MoveSink>`).
    ///
    /// Dispatch wrapper (close-gap D2, task 3.1): keeps the public API and
    /// forwards to [`Board::generate_moves_templated`] with `WHITE`
    /// const-folded so every `if white` pawn branch/shift specialises at
    /// compile time (Gigantua's colour template expansion, clean-room).
    pub fn generate_moves_into<S: MoveSink>(&self, sink: &mut S) {
        if cfg!(any()) && !self.is_chess960() && self.rights_raw() == 0 && self.ep == NO_EP {
            if self.turn() == Color::White {
                self.generate_moves_templated::<true, false, S>(sink);
            } else {
                self.generate_moves_templated::<false, false, S>(sink);
            }
        } else if self.turn() == Color::White {
            self.generate_moves_templated::<true, true, S>(sink);
        } else {
            self.generate_moves_templated::<false, true, S>(sink);
        }
    }

    #[inline(always)]
    fn generate_moves_cached<S: MoveSink>(&self, sink: &mut S) {
        if cfg!(any()) && !self.is_chess960() && self.rights_raw() == 0 && self.ep == NO_EP {
            if self.turn() == Color::White {
                self.generate_moves_templated::<true, false, S>(sink);
            } else {
                self.generate_moves_templated::<false, false, S>(sink);
            }
        } else if self.turn() == Color::White {
            self.generate_moves_templated::<true, true, S>(sink);
        } else {
            self.generate_moves_templated::<false, true, S>(sink);
        }
    }

    /// Colour-templated generation core: `WHITE` is a compile-time constant,
    /// so pawn push/capture shifts (`<<8/>>8/<<7/<<9/>>7/>>9`), offsets,
    /// promo/start ranks and the `PAWN_ATT` colour index all const-fold
    /// (monomorphised ×2 per sink, `LTO=fat`).
    #[cfg_attr(debug_assertions, inline(never))]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn generate_moves_templated<const WHITE: bool, const SPECIAL: bool, S: MoveSink>(
        &self,
        sink: &mut S,
    ) {
        let us = self.turn();
        let them = us.other();
        let ui = us.index();
        let ti = them.index();
        let ksq = self.king_index(ui);
        let occ = self.occupied();
        let their_bq = self.diagonal_sliders(ti);
        let their_rq = self.orthogonal_sliders(ti);

        // Enemy attack map with our king removed (x-ray safe king moves).
        let occ_no_king = occ ^ bit(ksq);
        let mut danger = 0u64;
        let possible_king = KING_ATT[ksq as usize] & !self.occ[ui];
        let mut needed = possible_king;
        let mut local = false;
        if cfg!(any()) && !self.is_chess960() {
            let rights = (self.rights_raw() >> ((1 - ui) * 2)) & 3;
            let shift = if WHITE { 0 } else { 56 };
            if rights == 0 || ksq == shift + 4 {
                local = true;
                if self.checkers == 0 || cfg!(all()) {
                    if rights & 1 != 0 && occ & (0x60u64 << shift) == 0 {
                        needed |= 0x60u64 << shift;
                    }
                    if rights & 2 != 0 && occ & (0x0eu64 << shift) == 0 {
                        needed |= 0x0cu64 << shift;
                    }
                }
            }
        }
        let targeted = (local && needed.count_ones() <= 3)
            || (cfg!(any())
                && self.rights_raw() & (3 << ((1 - ui) * 2)) == 0
                && possible_king.count_ones() <= 3);

        // If no king destination is available and no standard-geometry
        // castle can use the danger map, there is no consumer of that map.
        // Nonstandard castles use their own exact path/occupancy probes.

        let skip_danger = if possible_king != 0 {
            false
        } else if !SPECIAL || self.rights_raw() == 0 || ksq & 7 != 4 {
            true
        } else {
            let mut need = false;
            let rank_shift = ksq & 56;
            for kingside in [true, false] {
                let rb = crate::types::castle_right_bit(us, kingside) as usize;
                if self.rights_raw() & (1 << rb) == 0 {
                    continue;
                }
                if self.rook_index(rb) & 7 != if kingside { 7 } else { 0 } {
                    continue;
                }
                let between = if kingside { 0x60u64 } else { 0x0e };
                if occ & (between << rank_shift) == 0 {
                    need = true;
                }
            }
            !need
        };

        if skip_danger {
            // No king or castle step depends on danger.
        } else if targeted {
            let mut targets = needed;
            while targets != 0 {
                let to = pop_lsb(&mut targets);
                if cfg!(any()) {
                    let k = to as usize;
                    let leapers = (PAWN_ATT[ui][k] & self.bb(ti, Role::Pawn.index()))
                        | (KNIGHT_ATT[k] & self.bb(ti, Role::Knight.index()))
                        | (KING_ATT[k] & self.bb(ti, Role::King.index()));
                    if leapers != 0
                        || (crate::bitboard::EMPTY_BISHOP_RAYS[k] & their_bq != 0
                            && attacks::bishop_attacks(to, occ_no_king) & their_bq != 0)
                        || (crate::bitboard::EMPTY_ROOK_RAYS[k] & their_rq != 0
                            && attacks::rook_attacks(to, occ_no_king) & their_rq != 0)
                    {
                        danger |= bit(to);
                    }
                } else if self.attackers_to(to, them, occ_no_king) != 0 {
                    danger |= bit(to);
                }
            }
        } else {
            // Pawns — bulk shifts templated on WHITE (no runtime `them` branch, const-folded).
            {
                let pawns = self.bb(ti, Role::Pawn.index());
                if WHITE {
                    // `WHITE` true => us=White, them=Black -> Black pawns attack south.
                    danger |= (pawns & !crate::types::FILE_BB[0]) >> 9;
                    danger |= (pawns & !crate::types::FILE_BB[7]) >> 7;
                } else {
                    // us=Black, them=White -> White pawns attack north.
                    danger |= (pawns & !crate::types::FILE_BB[0]) << 7;
                    danger |= (pawns & !crate::types::FILE_BB[7]) << 9;
                }
            }
            let mut p = self.bb(ti, Role::Knight.index());

            {
                const ZONES: [u64; 64] = {
                    let mut t = [0; 64];
                    let mut i = 0;
                    while i < 64 {
                        let mut squares = KING_ATT[i];
                        if i & 7 == 4 {
                            squares |= 1u64 << (i - 2) | 1u64 << (i + 2);
                        }
                        while squares != 0 {
                            let sq = squares.trailing_zeros() as usize;
                            squares &= squares - 1;
                            t[i] |= KNIGHT_ATT[sq];
                        }
                        i += 1;
                    }
                    t
                };
                p &= ZONES[ksq as usize];
            }
            while p != 0 {
                let sq = pop_lsb(&mut p);
                danger |= KNIGHT_ATT[sq as usize];
            }
            danger |= KING_ATT[self.king_index(ti) as usize];

            let (bzone, rzone) = {
                const ZONES: [[u64; 2]; 64] = {
                    let mut t = [[0; 2]; 64];
                    let mut i = 0;
                    while i < 64 {
                        let mut squares = KING_ATT[i];
                        if i & 7 == 4 {
                            squares |= 1u64 << (i - 2) | 1u64 << (i + 2);
                        }
                        while squares != 0 {
                            let sq = squares.trailing_zeros() as usize;
                            squares &= squares - 1;
                            t[i][0] |= crate::bitboard::EMPTY_BISHOP_RAYS[sq];
                            t[i][1] |= crate::bitboard::EMPTY_ROOK_RAYS[sq];
                        }
                        i += 1;
                    }
                    t
                };
                (ZONES[ksq as usize][0], ZONES[ksq as usize][1])
            };

            let mut p = their_bq & bzone;
            while p != 0 {
                let sq = pop_lsb(&mut p);
                danger |= attacks::bishop_attacks(sq, occ_no_king);
            }
            let mut p = their_rq & rzone;
            while p != 0 {
                let sq = pop_lsb(&mut p);
                danger |= attacks::rook_attacks(sq, occ_no_king);
            }
        }
        // King steps (castling handled separately) — bulk via push_targets.
        {
            let king_targets = KING_ATT[ksq as usize] & !self.occ[ui] & !danger;
            sink.push_targets(ksq, king_targets);
        }

        let (checkers, pinned_hv, pinned_diag) = {
            let (sliders, hv, diag) =
                crate::movegen::geometry(ksq, occ, their_bq, their_rq, self.occ[ui]);
            let check = sliders
                | (PAWN_ATT[ui][ksq as usize] & self.bb(ti, Role::Pawn.index()))
                | (KNIGHT_ATT[ksq as usize] & self.bb(ti, Role::Knight.index()))
                | (KING_ATT[ksq as usize] & self.bb(ti, Role::King.index()));
            (check, hv, diag)
        };

        if popcount(checkers) >= 2 {
            return; // double check: only king moves are legal
        }

        // When in check, non-king moves must capture the checker or block it.
        let allowed = if checkers == 0 {
            !0u64
        } else {
            let csq = lsb(checkers);
            bit(csq) | BETWEEN[ksq as usize][csq as usize]
        };

        // Split pinned masks (ultrachess compute_pinned_split, enemy occupancy blocks rays).

        let pinned_any = pinned_hv | pinned_diag;

        // Fast path when nothing is pinned (common, startpos) — avoids extra
        // ANDs and second loops for pinned sliders.
        if pinned_any == 0 {
            {
                let mut p = self.bb(ui, Role::Knight.index());
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = KNIGHT_ATT[from as usize] & !self.occ[ui] & allowed;
                    sink.push_targets(from, t);
                }
            }
            {
                let mut p = self.diagonal_sliders(ui);
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = attacks::bishop_attacks(from, occ) & !self.occ[ui] & allowed;
                    sink.push_targets(from, t);
                }
            }
            {
                let mut p = self.orthogonal_sliders(ui);
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = attacks::rook_attacks(from, occ) & !self.occ[ui] & allowed;
                    sink.push_targets(from, t);
                }
            }
        } else {
            // Knights (a pinned knight can never move) — split avoids LINE load.
            {
                let knights = self.bb(ui, Role::Knight.index()) & !pinned_any;
                let mut p = knights;
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = KNIGHT_ATT[from as usize] & !self.occ[ui] & allowed;
                    sink.push_targets(from, t);
                }
            }

            // Bishops and queens (diagonal moves) — unpinned bulk, pinned_diag via LINE.
            {
                let bq = self.diagonal_sliders(ui);
                // Unpinned (and hv-pinned bishops are stuck — skip).
                let bq_unpinned = bq & !pinned_hv & !pinned_diag;
                let mut p = bq_unpinned;
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = attacks::bishop_attacks(from, occ) & !self.occ[ui] & allowed;
                    sink.push_targets(from, t);
                }
                // Pinned diagonally: only along pin_line (LINE[king][from]).
                let mut p = bq & pinned_diag;
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = attacks::bishop_attacks(from, occ)
                        & !self.occ[ui]
                        & allowed
                        & crate::bitboard::LINE[ksq as usize][from as usize];
                    sink.push_targets(from, t);
                }
            }

            // Rooks and queens (straight moves) — unpinned bulk, pinned_hv via LINE.
            {
                let rq = self.orthogonal_sliders(ui);
                let rq_unpinned = rq & !pinned_hv & !pinned_diag;
                let mut p = rq_unpinned;
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = attacks::rook_attacks(from, occ) & !self.occ[ui] & allowed;
                    sink.push_targets(from, t);
                }
                let mut p = rq & pinned_hv;
                while p != 0 {
                    let from = pop_lsb(&mut p);
                    let t = attacks::rook_attacks(from, occ)
                        & !self.occ[ui]
                        & allowed
                        & crate::bitboard::LINE[ksq as usize][from as usize];
                    sink.push_targets(from, t);
                }
            }
        }

        self.gen_pawn_moves_templated::<WHITE, SPECIAL, S>(
            sink,
            allowed,
            pinned_hv,
            pinned_diag,
            ksq,
        );

        // Castling is only possible when not in check.
        if SPECIAL && checkers == 0 {
            self.gen_castling_sink(sink, danger);
        }
    }

    /// Pawn move generation via `MoveSink` bulk shifts (promo split) + per-pinned
    /// handling — runtime colour branch (2 monomorphisations per sink vs 4 with
    /// `WHITE` const, smaller `.text`, better icache).
    fn gen_pawn_moves_templated<const WHITE: bool, const SPECIAL: bool, S: MoveSink>(
        &self,
        sink: &mut S,
        allowed: u64,
        pinned_hv: u64,
        pinned_diag: u64,
        ksq: u8,
    ) {
        let us = self.turn();
        let ui = us.index();
        let occ = self.occupied();
        let them_occ = self.occ[us.other().index()];
        let empty = !occ;
        let pawns = self.bb(ui, Role::Pawn.index());
        let pinned_any = pinned_hv | pinned_diag;

        // Bulk for unpinned pawns — `north(pawns)&!occ&check_mask` split promo/non-promo.
        let unpinned = pawns & !pinned_any;
        if unpinned != 0 {
            let promo_rank = if WHITE {
                crate::types::RANK_BB[7]
            } else {
                crate::types::RANK_BB[0]
            };

            // Single pushes: north(pawns) & empty
            let single = if WHITE { unpinned << 8 } else { unpinned >> 8 } & empty;
            let single_allowed = single & allowed;

            // Double pushes: pawns on start rank with both squares empty.

            let intermediate = single
                & if WHITE {
                    crate::types::RANK_BB[2]
                } else {
                    crate::types::RANK_BB[5]
                };
            let double = if WHITE {
                intermediate << 8
            } else {
                intermediate >> 8
            } & empty
                & allowed;

            // Captures — bulk shifts with file masks.
            let (left_caps, right_caps, left_off, right_off): (u64, u64, i8, i8) = if WHITE {
                let l = (unpinned & !crate::types::FILE_BB[0]) << 7 & them_occ & allowed;
                let r = (unpinned & !crate::types::FILE_BB[7]) << 9 & them_occ & allowed;
                (l, r, 7, 9)
            } else {
                let l = (unpinned & !crate::types::FILE_BB[0]) >> 9 & them_occ & allowed;
                let r = (unpinned & !crate::types::FILE_BB[7]) >> 7 & them_occ & allowed;
                (l, r, -9, -7)
            };

            sink.push_pawn_batch(
                single_allowed,
                double,
                left_caps,
                right_caps,
                promo_rank,
                if WHITE { 8 } else { -8 },
                left_off,
                right_off,
            );
        }

        // Pinned pawns — per-pawn with pin line (LINE[king][from]) masking.
        let mut p = pawns & pinned_any;
        while p != 0 {
            let from = pop_lsb(&mut p);
            let allowed_here = allowed & crate::bitboard::LINE[ksq as usize][from as usize];
            // For pinned pawns, forward vs capture legality depends on pin direction:
            // hv pins allow only file moves, diag pins allow only captures along pin.
            // Masking with pin_line achieves this: pushes/captures off pin_line are stripped.
            // Reuse the original per-pawn logic but via sink.push_one.
            let promo_rank: u8 = if WHITE { 7 } else { 0 };
            let start_rank: u8 = if WHITE { 1 } else { 6 };

            // Pushes (single/double) — intersect with pin_line.
            let one_empty = (if WHITE {
                bit(from) << 8
            } else {
                bit(from) >> 8
            }) & empty;
            if one_empty != 0 {
                if from / 8 == start_rank {
                    let two = (if WHITE {
                        one_empty << 8
                    } else {
                        one_empty >> 8
                    }) & empty
                        & allowed_here;
                    if two != 0 {
                        let to = lsb(two);
                        sink.push_one(Move::new(Square(from), Square(to), None));
                    }
                }
                if one_empty & allowed_here != 0 {
                    let to = lsb(one_empty);
                    if to / 8 == promo_rank {
                        for r in [Role::Queen, Role::Rook, Role::Bishop, Role::Knight] {
                            sink.push_one(Move::new(Square(from), Square(to), Some(r)));
                        }
                    } else {
                        sink.push_one(Move::new(Square(from), Square(to), None));
                    }
                }
            }

            // Captures (including promo split).
            let att = PAWN_ATT[ui][from as usize];
            let mut caps = att & them_occ & allowed_here;
            while caps != 0 {
                let to = pop_lsb(&mut caps);
                if to / 8 == promo_rank {
                    for r in [Role::Queen, Role::Rook, Role::Bishop, Role::Knight] {
                        sink.push_one(Move::new(Square(from), Square(to), Some(r)));
                    }
                } else {
                    sink.push_one(Move::new(Square(from), Square(to), None));
                }
            }

            // En passant for pinned pawn — must still verify discovered check via simulation
            // (capturing two pawns, rank pin). Handled in common EP section below so we skip here
            // to avoid double-count; EP is handled after the pinned loop for all pawns via scan.
        }

        // En passant — verified by direct simulation (handles rank pins through both
        // disappearing pawns and check-evasion-by-EP). Works for pinned & unpinned.
        if SPECIAL && self.ep != crate::types::NO_EP {
            let ep = self.ep;
            let cap_sq = if WHITE { ep - 8 } else { ep + 8 };
            // Iterate candidate pawns that geometrically can capture EP.
            let mut p = if cfg!(all()) {
                pawns & PAWN_ATT[us.other().index()][ep as usize]
            } else {
                pawns
            };
            while p != 0 {
                let from = pop_lsb(&mut p);
                let att = PAWN_ATT[ui][from as usize];
                if att & bit(ep) == 0 {
                    continue;
                }
                // For en-passant to be pseudo-legal, the capture must also respect
                // check_mask when in check (EP capturing the checker or blocking).
                // The allowed mask already encodes check evasion; EP destination must be in allowed
                // or the capture must expose? Actually EP capture's destination is ep, so if checkers
                // exists, ep must be capture/block. Our generic allowed check applies:
                // if checkers !=0 and bit(ep) not in allowed, EP cannot be legal (except when
                // EP captures checker pawn? But pawn double push checker is not on ep square.
                // We'll enforce allowed for EP as well.
                if allowed != !0u64 && bit(ep) & allowed == 0 {
                    // However EP can still be legal when it captures the checker pawn that is not on ep
                    // (the pawn that moved 2 squares). In double-check scenario we already early-return.
                    // In single check, EP captures the pawn that moved, but checker is that pawn? No.
                    // Double push checker is pawn on its destination? Actually checker could be pawn that just pushed
                    // but EP captures it on different square (the passed square). That EP capture does capture checker
                    // even though destination not equal checker square, because checker is on cap_sq? Wait.
                    // For EP to capture checker, the pawn that gave check via double push would be on cap_sq?
                    // Let's keep simple: EP legality is decided by simulation below, which includes discovered check.
                    // So we still simulate even if bit(ep) not in allowed — simulation will show attacker still exists.
                    // So we don't skip on allowed for EP; we simulate and let attackers decide.
                }
                let occ_after = (occ ^ bit(from) ^ bit(cap_sq)) | bit(ep);
                let ti = us.other().index();
                let their_pawns = self.bb(ti, Role::Pawn.index()) & !bit(cap_sq);
                let ksq_after = self.king_index(ui);
                // Use the occupancy after EP for sliding attacks.
                let mut attackers =
                    attacks::bishop_attacks(ksq_after, occ_after) & (self.diagonal_sliders(ti));
                attackers |=
                    attacks::rook_attacks(ksq_after, occ_after) & (self.orthogonal_sliders(ti));
                attackers |= KNIGHT_ATT[ksq_after as usize] & self.bb(ti, Role::Knight.index());
                attackers |= PAWN_ATT[ui][ksq_after as usize] & their_pawns;
                attackers |= KING_ATT[ksq_after as usize] & self.bb(ti, Role::King.index());
                if attackers == 0 {
                    sink.push_one(Move::new(Square(from), Square(ep), None));
                }
            }
        }
    }

    /// Castling generation via `MoveSink` (never while in check; caller gates).
    fn gen_castling_sink<S: MoveSink>(&self, sink: &mut S, danger: u64) {
        let us = self.turn();
        let ui = us.index();
        let ksq = self.king_index(ui);

        for rb in [
            crate::types::castle_right_bit(us, true) as usize,
            crate::types::castle_right_bit(us, false) as usize,
        ] {
            if self.rights_raw() & (1 << rb) == 0 {
                continue;
            }
            let rook = self.rook_index(rb);
            let kingside = rb % 2 == 0;
            if ksq & 7 == 4 && (rook & 7) == if kingside { 7 } else { 0 } {
                let rank = ksq >> 3;
                let kf = (rank << 3) | if kingside { 6 } else { 2 };
                let between = if kingside {
                    bit(kf - 1) | bit(kf)
                } else {
                    bit(kf - 1) | bit(kf) | bit(kf + 1)
                };
                let safe = if kingside {
                    bit(kf - 1) | bit(kf)
                } else {
                    bit(kf) | bit(kf + 1)
                };
                if self.occupied() & between == 0 && danger & safe == 0 {
                    sink.push_one(Move::new(Square(ksq), Square(rook), None));
                }
            } else if self.castle_path(rb).is_some() {
                sink.push_one(Move::new(Square(ksq), Square(rook), None));
            }
        }
    }

    /// Pawn moves: single/double pushes, captures, promotions, en passant.
    fn gen_pawn_moves(
        &self,
        moves: &mut ArrayVec<Move, MAX_MOVES>,
        allowed: u64,
        pinned: u64,
        pin_line: &[u64; 64],
    ) {
        let us = self.turn();
        let them = us.other();
        let ui = us.index();
        let white = us == Color::White;
        let occ = self.occupied();
        let them_occ = self.occ[them.index()];
        let start_rank: u8 = if white { 1 } else { 6 };
        let promo_rank: u8 = if white { 7 } else { 0 };

        let mut p = self.bb(ui, Role::Pawn.index());
        while p != 0 {
            let from = pop_lsb(&mut p);
            let allowed_here = if pinned & bit(from) != 0 {
                allowed & pin_line[from as usize]
            } else {
                allowed
            };

            // Pushes.
            let one_empty = (if white {
                bit(from) << 8
            } else {
                bit(from) >> 8
            }) & !occ;
            if one_empty != 0 {
                if from / 8 == start_rank {
                    let two = (if white {
                        one_empty << 8
                    } else {
                        one_empty >> 8
                    }) & !occ
                        & allowed_here;
                    if two != 0 {
                        let to = crate::bitboard::lsb(two);
                        moves.push(Move::new(Square(from), Square(to), None));
                    }
                }
                if one_empty & allowed_here != 0 {
                    let to = crate::bitboard::lsb(one_empty);
                    if to / 8 == promo_rank {
                        for r in [Role::Queen, Role::Rook, Role::Bishop, Role::Knight] {
                            moves.push(Move::new(Square(from), Square(to), Some(r)));
                        }
                    } else {
                        moves.push(Move::new(Square(from), Square(to), None));
                    }
                }
            }

            // Captures.
            let att = PAWN_ATT[ui][from as usize];
            let mut caps = att & them_occ & allowed_here;
            while caps != 0 {
                let to = pop_lsb(&mut caps);
                if to / 8 == promo_rank {
                    for r in [Role::Queen, Role::Rook, Role::Bishop, Role::Knight] {
                        moves.push(Move::new(Square(from), Square(to), Some(r)));
                    }
                } else {
                    moves.push(Move::new(Square(from), Square(to), None));
                }
            }

            // En passant: verified by direct simulation, which correctly
            // handles rank pins through both disappearing pawns and
            // check-evasion-by-EP (capturing the double-pushed checker).
            if self.ep != NO_EP && att & bit(self.ep) != 0 {
                let ep = self.ep;
                let cap_sq = if white { ep - 8 } else { ep + 8 };
                let occ_after = (occ ^ bit(from) ^ bit(cap_sq)) | bit(ep);
                let ti = them.index();
                let their_pawns = self.bb(ti, Role::Pawn.index()) & !bit(cap_sq);
                let ksq = self.king_index(ui);
                let mut attackers =
                    attacks::bishop_attacks(ksq, occ_after) & (self.diagonal_sliders(ti));
                attackers |= attacks::rook_attacks(ksq, occ_after) & (self.orthogonal_sliders(ti));
                attackers |= KNIGHT_ATT[ksq as usize] & self.bb(ti, Role::Knight.index());
                attackers |= PAWN_ATT[ui][ksq as usize] & their_pawns;
                attackers |= KING_ATT[ksq as usize] & self.bb(ti, Role::King.index());
                if attackers == 0 {
                    moves.push(Move::new(Square(from), Square(ep), None));
                }
            }
        }
    }

    /// Validates one castling right (path-based, ADR-003 decision D4):
    /// all squares strictly between king and rook, the king's transit squares
    /// and both final squares empty (the king's and rook's own squares
    /// excluded), and every square on the king's path safe in the
    /// appropriate occupancy: original for the start, king removed for
    /// transit, and relocated rook/king for the destination.
    /// Returns the (king_final, rook_final) squares.
    fn castle_path(&self, right_bit: usize) -> Option<(u8, u8)> {
        let ksq = self.king_index(self.turn().index());
        let rook = self.rook_index(right_bit);
        let kingside = (right_bit & 1) == 0; // bits 0, 2 = kingside; 1, 3 = queenside
        let rank = ksq >> 3;
        let kf = (rank << 3) | if kingside { 6 } else { 2 };
        let rf = (rank << 3) | if kingside { 5 } else { 3 };
        let them = self.turn().other();

        // Emptiness: strictly between king and rook, king's transit squares,
        // and both final squares — minus the king's and rook's own squares
        // (evaluated via precomputed CASTLE_PATH bitmask table).
        let need_empty = CASTLE_PATH[(ksq & 7) as usize][(rook & 7) as usize] << (rank << 3);
        if self.occupied() & need_empty != 0 {
            return None;
        }

        // The rook must not shield a king that was already in check.
        // Transit uses the original rook and a vacated king square; only
        // the destination uses the final occupancy. This also covers a
        // stationary king or rook and king/rook swaps in Chess960.
        let occ = self.occupied();
        if self.attackers_to(ksq, them, occ) != 0 {
            return None;
        }
        let transit_occ = occ & !bit(ksq);
        let mut transit = BETWEEN[ksq as usize][kf as usize];
        while transit != 0 {
            let square = pop_lsb(&mut transit);
            if self.attackers_to(square, them, transit_occ) != 0 {
                return None;
            }
        }
        let final_occ = (occ & !(bit(ksq) | bit(rook))) | bit(kf) | bit(rf);
        if self.attackers_to(kf, them, final_occ) != 0 {
            return None;
        }
        Some((kf, rf))
    }

    /// Full legality of a castling move encoded **king-from → rook-square**.
    fn is_castling_move(&self, from: u8, to: u8) -> bool {
        let us = self.turn();
        let ui = us.index();
        if from != self.king_index(ui) {
            return false;
        }
        let kingside = (to & 7) > (from & 7);
        let rb = crate::types::castle_right_bit(us, kingside) as usize;
        if self.rights_raw() & (1 << rb) == 0 || self.rook_index(rb) != to {
            return false;
        }
        self.castle_path(rb).is_some()
    }

    /// Castling generation (never while in check; the caller gates on
    /// `checkers == 0`). Emits moves as **king-from → rook-square**
    /// (ADR-003, decision D3) for both standard chess and Chess960; the
    /// destination square holds the mover's own rook.
    #[allow(dead_code)]
    fn gen_castling(&self, moves: &mut ArrayVec<Move, MAX_MOVES>, danger: u64) {
        let us = self.turn();
        let ui = us.index();
        let ksq = self.king_index(ui);
        for rb in [
            crate::types::castle_right_bit(us, true) as usize,
            crate::types::castle_right_bit(us, false) as usize,
        ] {
            if self.rights_raw() & (1 << rb) == 0 {
                continue;
            }
            let rook = self.rook_index(rb);
            let kingside = rb % 2 == 0;
            // Standard-geometry fast path (king on the e-file, rook on the
            // a/h-file): provably identical to the path-based check — the
            // h1/a1/d1/f1 square set means the rook can neither uncover nor
            // block a relevant attack ray — but reuses the precomputed
            // king-removed danger map instead of per-square attack probes.
            if ksq & 7 == 4 && (rook & 7) == if kingside { 7 } else { 0 } {
                let rank = ksq >> 3;
                let kf = (rank << 3) | if kingside { 6 } else { 2 };
                let between = if kingside {
                    bit(kf - 1) | bit(kf) // f, g
                } else {
                    bit(kf - 1) | bit(kf) | bit(kf + 1) // b, c, d
                };
                let safe = if kingside {
                    bit(kf - 1) | bit(kf) // f, g
                } else {
                    bit(kf) | bit(kf + 1) // c, d
                };
                if self.occupied() & between == 0 && danger & safe == 0 {
                    moves.push(Move::new(Square(ksq), Square(rook), None));
                }
            } else if self.castle_path(rb).is_some() {
                moves.push(Move::new(Square(ksq), Square(rook), None));
            }
        }
    }
}

impl Board {
    /// Generates every pseudo-legal move into a stack-allocated
    /// `ArrayVec<Move, 256>` (zero heap allocations): piece moves without
    /// king-safety filtering, for engines that apply their own legality
    /// handling (ADR-003, decision D6).
    ///
    /// Castling words carry full path-based legality (the king-path safety
    /// check cannot be restored by a later filter), so:
    /// `legal_moves() == pseudo_legal_moves().filter(|m| { let mut b = *self;
    /// let mover = b.turn(); b.make_move_unchecked(m); !b.king_attacked(mover) })`.
    pub fn pseudo_legal_moves(&self) -> ArrayVec<Move, MAX_MOVES> {
        let us = self.turn();
        let ui = us.index();
        let occ = self.occupied();
        let mut moves = ArrayVec::new();

        // Knights.
        let mut p = self.bb(ui, Role::Knight.index());
        while p != 0 {
            let from = pop_lsb(&mut p);
            let mut t = KNIGHT_ATT[from as usize] & !self.occ[ui];
            while t != 0 {
                let to = pop_lsb(&mut t);
                moves.push(Move::new(Square(from), Square(to), None));
            }
        }

        // Bishops and queens (diagonals).
        let mut p = self.diagonal_sliders(ui);
        while p != 0 {
            let from = pop_lsb(&mut p);
            let mut t = attacks::bishop_attacks(from, occ) & !self.occ[ui];
            while t != 0 {
                let to = pop_lsb(&mut t);
                moves.push(Move::new(Square(from), Square(to), None));
            }
        }

        // Rooks and queens (straights).
        let mut p = self.orthogonal_sliders(ui);
        while p != 0 {
            let from = pop_lsb(&mut p);
            let mut t = attacks::rook_attacks(from, occ) & !self.occ[ui];
            while t != 0 {
                let to = pop_lsb(&mut t);
                moves.push(Move::new(Square(from), Square(to), None));
            }
        }

        // King steps (castling handled below with full path legality).
        let ksq = self.king_index(ui);
        let mut p = KING_ATT[ksq as usize] & !self.occ[ui];
        while p != 0 {
            let to = pop_lsb(&mut p);
            moves.push(Move::new(Square(ksq), Square(to), None));
        }

        // Pawns: pushes, captures, promotions, en passant (en passant is
        // verified by direct simulation inside the generator, castling by the
        // full path check below — both are safe under a king-safety filter).
        self.gen_pawn_moves(&mut moves, !0u64, 0, &[0u64; 64]);

        let wk = crate::types::castle_right_bit(us, true) as usize;
        let wq = crate::types::castle_right_bit(us, false) as usize;
        for rb in [wk, wq] {
            if self.rights_raw() & (1 << rb) != 0 && self.castle_path(rb).is_some() {
                moves.push(Move::new(
                    Square(self.king_index(ui)),
                    Square(self.rook_index(rb)),
                    None,
                ));
            }
        }

        moves
    }
}

impl Board {
    // -- making and unmaking moves ------------------------------------------

    /// Applies `mv` without any legality validation (fast internal path).
    /// Returns the [`Undo`] information needed by `unmake_move`.
    ///
    /// Maintains `checkers` (cached attackers to the new side-to-move's king)
    /// for branch-free `in_check()` (0.32ns) and increments/decrements `hash`
    /// for `zobrist()` load (0.34ns). Cost +2ns/make `attackers_to` to refresh
    /// `checkers` is kept per `BENCH.md: Deliberate make+unmake tradeoff`.
    #[inline(always)]
    fn make_move_unchecked_with<const HASH: bool, const CHECKERS: bool>(
        &mut self,
        mv: Move,
    ) -> Undo {
        self.make_move_hinted::<HASH, CHECKERS, false>(mv, EMPTY)
    }

    #[inline(always)]
    fn make_move_hinted<const HASH: bool, const CHECKERS: bool, const HINT: bool>(
        &mut self,
        mv: Move,
        code: u8,
    ) -> Undo {
        {
            if self.turn() == Color::White {
                return self.make_move_impl::<HASH, CHECKERS, HINT, 1, false>(mv, code, EMPTY);
            }
            return self.make_move_impl::<HASH, CHECKERS, HINT, 0, false>(mv, code, EMPTY);
        }
    }

    #[cfg_attr(debug_assertions, inline(never))]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn make_move_impl<
        const HASH: bool,
        const CHECKERS: bool,
        const HINT: bool,
        const SIDE: u8,
        const PREPARED: bool,
    >(
        &mut self,
        mv: Move,
        hint: u8,
        capture_hint: u8,
    ) -> Undo {
        {
            let mut full = Undo {
                hash: self.hash,
                checkers: self.checkers,
                castling: self.rights_raw(),
                ep: self.ep,
                halfmove: self.halfmove,
                fullmove: self.fullmove,
                captured: EMPTY,
                castled: false,
            };
            let small = self.make_move_transition::<HASH, CHECKERS, HINT, SIDE, PREPARED>(
                mv,
                hint,
                capture_hint,
            );
            full.captured = small.captured;
            full.castled = small.castled;

            full
        }
    }

    // Independently implemented parallel role-plane mutation: remove
    // both endpoints from each plane, then insert the destination in
    // the plane that contained the source. For equal-role captures this
    // naturally keeps the target bit. No dynamic role-indexed store.

    // Fuse role-plane updates with geometric checker filtering. The
    // newly mutated vector lanes feed the checker masks directly, avoiding
    // a second dependent role-plane load and preserving exact attacks
    // even for permissive or pseudo-legal positions.

    // Outline ordinary captures only. The normal quiet transition
    // stays inline, and the capture helper preserves the same role,
    // occupancy and incremental Polyglot update as the inline path.

    // Decode both endpoints of a capture from the same three binary
    // role masks. Role bitboards are disjoint: P=0,N=1,B=2,R=3,Q=4,K=5.
    // An empty square decodes to zero; callers test occupancy separately.

    // Geometry selects a smaller set of plausible moving roles; verify
    // the selected plane, then use exact old lookup for all other inputs.
    // This preserves unchecked/pseudo-legal behavior, not just legal moves.

    // One padded EP key and capturer mask row. Never add a non-relevant
    // file key; the no-EP sentinel has zero data. Branchless cancellation
    // of previous EP contribution with a mask derived from actual pawns.

    // Role-specialized ordinary transition. The dispatch is outside this
    // kernel, so a static role selects both the mutation and Polyglot row.
    // All special cases continue through the existing general transition.

    #[inline(always)]
    fn ordinary_role_kernel<
        const R: usize,
        const HASH: bool,
        const CHECKERS: bool,
        const SIDE: u8,
        const QUIET: bool,
    >(
        &mut self,
        from: u8,
        to: u8,
        f: u64,
        t: u64,
        enemy: u64,
        us: Color,
    ) -> TransitionUndo {
        let ui = if SIDE < 2 { SIDE as usize } else { us.index() };
        let ti = ui ^ 1;

        let mut hash = self.hash;

        if HASH && self.ep_relevant(self.ep, us) {
            hash ^= zobrist::ep_key(Square(self.ep));
        }
        let mut captured = EMPTY;
        if !QUIET && enemy != 0 {
            let cap = self.role_at_occupied(to, us.other()) as usize;
            captured = (ti * 6 + cap) as u8;
            self.bb_remove(ti, cap, t);
            self.occ[ti] ^= t;
            hash ^= zobrist::piece_key_indices(ti, cap, to);
        }
        self.bb_toggle(ui, R, f ^ t);
        self.occ[ui] ^= f ^ t;

        {
            hash ^= zobrist::piece_move_delta::<HASH>(ui, R, from, to);
        }
        if R == 5 {
            self.set_king_index(ui, to);
        }
        // For non-king moves neither standard nor Chess960 rights can
        // change away from the home ranks; retain the full fallback.
        if self.rights_raw() != 0 {
            let old = self.rights_raw();
            let cleared = old & !self.castle_rights_after(R as u8, us, from, to);
            if cleared != 0 {
                self.set_castling(old ^ cleared);
                if HASH {
                    hash ^= self.castle_rights_hash(cleared);
                }
            }
        }
        self.ep = NO_EP;
        if R == 0 && from.abs_diff(to) == 16 {
            let ep = (from + to) / 2;
            self.ep = ep;

            if HASH && self.ep_relevant(ep, us.other()) {
                hash ^= zobrist::ep_key(Square(ep));
            }
        }
        self.halfmove = if R == 0 || (!QUIET && enemy != 0) {
            0
        } else {
            self.halfmove.saturating_add(1)
        };
        self.fullmove = self.fullmove.saturating_add((us == Color::Black) as u16);
        self.hash = hash;
        self.set_turn(us.other());

        if CHECKERS {
            self.checkers = self.attackers_to(self.king_index(ti), us, self.occupied());
        }
        TransitionUndo {
            captured,
            castled: false,
        }
    }

    #[inline(always)]
    fn make_move_transition<
        const HASH: bool,
        const CHECKERS: bool,
        const HINT: bool,
        const SIDE: u8,
        const PREPARED: bool,
    >(
        &mut self,
        mv: Move,
        hint: u8,
        capture_hint: u8,
    ) -> TransitionUndo {
        {
            let us = if SIDE == 1 {
                Color::White
            } else if SIDE == 0 {
                Color::Black
            } else {
                self.turn()
            };
            let ui = us.index();
            let ti = us.other().index();
            let from = mv.from().0;
            let to = mv.to().0;
            let f = bit(from);
            let t = bit(to);
            let enemy = self.occ[ti] & t;

            let role = if HINT {
                hint % 6
            } else {
                {
                    {
                        self.role_at_occupied(from, us)
                    }
                }
            };

            let ordinary = (mv.word() >> 12).wrapping_sub(1) >= 4;

            if !PREPARED
                && ordinary
                && self.occ[ui] & t == 0
                && !(role == 0 && from & 7 != to & 7 && enemy == 0)
            {
                {
                    macro_rules! kernel {
                        ($r:literal) => {{
                            #[cfg(any())]
                            if enemy == 0 {
                                return self
                                    .ordinary_role_kernel::<$r, HASH, CHECKERS, SIDE, true>(
                                        from, to, f, t, enemy, us,
                                    );
                            }
                            self.ordinary_role_kernel::<$r, HASH, CHECKERS, SIDE, false>(
                                from, to, f, t, enemy, us,
                            )
                        }};
                    }
                    match role {
                        0 => return kernel!(0),
                        1 => return kernel!(1),

                        _ => {}
                    }
                }

                let mut hash = self.hash;

                if HASH && self.ep_relevant(self.ep, us) {
                    hash ^= zobrist::ep_key(Square(self.ep));
                }
                let mut captured = EMPTY;

                let vector = false;

                if enemy != 0 {
                    {
                        let cap = self.role_at_occupied(to, us.other()) as usize;
                        captured = (ti * 6 + cap) as u8;

                        if !vector {
                            self.bb_remove(ti, cap, t);
                        }
                        self.occ[ti] ^= t;

                        {
                            hash ^= zobrist::piece_key_indices(ti, cap, to);
                        }
                    }
                }

                {
                    self.bb_toggle(ui, role as usize, f ^ t);
                }
                self.occ[ui] ^= f ^ t;

                {
                    hash ^= zobrist::piece_move_delta::<HASH>(ui, role as usize, from, to);
                }
                if role == 5 {
                    self.set_king_index(ui, to);
                }

                if self.rights_raw() != 0 {
                    let old = self.rights_raw();

                    let cleared = old & !self.castle_rights_after(role, us, from, to);
                    if cleared != 0 {
                        self.set_castling(old ^ cleared);
                        if HASH {
                            hash ^= self.castle_rights_hash(cleared);
                        }
                    }
                }

                {
                    self.ep = NO_EP;
                    if role == 0 && from.abs_diff(to) == 16 {
                        let ep = (from + to) / 2;
                        self.ep = ep;

                        let relevant = self.ep_relevant(ep, us.other());
                        if HASH && relevant {
                            hash ^= zobrist::ep_key(Square(ep));
                        }
                    }
                }

                {
                    self.halfmove = if role == 0 || enemy != 0 {
                        0
                    } else {
                        self.halfmove.saturating_add(1)
                    };
                }
                self.fullmove = self.fullmove.saturating_add((us == Color::Black) as u16);
                self.hash = hash;
                self.set_turn(us.other());
                if CHECKERS {
                    {
                        self.checkers = self.attackers_to(self.king_index(ti), us, self.occupied());
                    }
                }
                return TransitionUndo {
                    captured,
                    castled: false,
                };
            }
        }
        self.make_move_general::<HASH, CHECKERS, HINT, SIDE, PREPARED>(mv, hint, capture_hint)
    }

    #[inline(never)]

    fn make_move_general<
        const HASH: bool,
        const CHECKERS: bool,
        const HINT: bool,
        const SIDE: u8,
        const PREPARED: bool,
    >(
        &mut self,
        mv: Move,
        hint: u8,
        capture_hint: u8,
    ) -> TransitionUndo {
        // A pass is not a move with squares. Every entry that could reach here
        // dispatches `Move::NULL` onto the null transition first, so finding one
        // means a new entry point bypassed that dispatch — fail loudly in debug
        // rather than corrupting the board in release.
        debug_assert!(!mv.is_null(), "null move reached the generic make body");

        let mut undo = TransitionUndo {
            captured: EMPTY,
            castled: false,
        };

        let from = mv.from().0;
        let to = mv.to().0;
        let us = if SIDE == 1 {
            Color::White
        } else if SIDE == 0 {
            Color::Black
        } else {
            self.turn()
        };
        let them = us.other();

        let role = if HINT {
            hint % 6
        } else {
            self.role_at_occupied(from, us)
        };

        let moved = role + us as u8 * 6;

        debug_assert_ne!(moved, EMPTY, "make_move on empty square");

        let is_pawn = role == Role::Pawn as u8;
        let diag = from & 7 != to & 7;

        // Hash out the old en-passant contribution (relevance uses the
        // mover's pawns, which have not changed yet).
        if HASH && self.ep_relevant(self.ep, us) {
            self.hash ^= zobrist::ep_key(Square(self.ep));
        }

        // Independent normal-move kernel: avoid decoding color/role a second
        // time, keep a single XOR for the moved role and color occupancy.

        if (if cfg!(any()) {
            mv.0 >> 12 == 0
        } else {
            mv.promotion().is_none()
        }) && self.occupied() & bit(to) == 0
            && !(is_pawn && diag)
        {
            let ui = us.index();
            let ti = them.index();

            {
                self.bb_remove(ui, role as usize, bit(from));
                self.bb_add(ui, role as usize, bit(to));
            }
            self.occ[ui] ^= bit(from) ^ bit(to);
            if role == Role::King as u8 {
                self.set_king_index(ui, to);
            }
            // Preserve the baseline's partial/stale piece hash update on CHECKERS-only makes.
            self.hash ^= zobrist::piece_move_delta::<false>(ui, role as usize, from, to);
            if self.rights_raw() != 0 {
                let new_castling = self.rights_raw() & self.castle_rights_after(role, us, from, to);
                if HASH && new_castling != self.rights_raw() {
                    self.hash ^= self.castle_rights_hash(self.rights_raw() ^ new_castling);
                }
                self.set_castling(new_castling);
            }
            self.ep = if is_pawn && to.abs_diff(from) == 16 {
                (from + to) / 2
            } else {
                NO_EP
            };
            if HASH && self.ep_relevant(self.ep, them) {
                self.hash ^= zobrist::ep_key(Square(self.ep));
            }
            if is_pawn {
                self.halfmove = 0;
            } else {
                self.halfmove = self.halfmove.saturating_add(1);
            }
            if us == Color::Black {
                self.fullmove = self.fullmove.saturating_add(1);
            }
            self.set_turn(them);
            if HASH {
                self.hash ^= zobrist::turn_key();
            }
            if CHECKERS {
                self.checkers = self.attackers_to(self.king_index(ti), us, self.occupied());
            }
            return undo;
        }

        // Castling is encoded king-from → rook-square (ADR-003, decision D3):
        // a king move landing on the mover's own rook. Unambiguous — a normal
        // king move can never land on an own rook. Fast dest lookup: own vs them.
        let dest = if self.occ[us.index()] & bit(to) != 0 {
            self.piece_code_at_color(to, us)
        } else if self.occ[them.index()] & bit(to) != 0 {
            self.piece_code_at_color(to, them)
        } else {
            EMPTY
        };
        let is_castle = role == Role::King as u8
            && dest != EMPTY
            && dest % 6 == Role::Rook as u8
            && (dest / 6) == us as u8;

        // Captures (including en passant onto an empty square).
        let mut captured_sq = to;
        if is_pawn && diag && dest == EMPTY {
            captured_sq = if us == Color::White { to - 8 } else { to + 8 };
        }
        if !is_castle && captured_sq != from {
            if captured_sq != to {
                // En passant: captured pawn is always opponent pawn on cap_sq.
                let cap = self.pawn_code_at(captured_sq, them);
                if cap != EMPTY {
                    undo.captured = cap;
                    self.remove_piece(captured_sq, cap);
                }
            } else if dest != EMPTY {
                // Normal capture: dest already holds the captured piece.
                undo.captured = dest;
                self.remove_piece(to, dest);
            }
        }

        // Move the piece (handling promotion and castling rook relocation).
        match mv.promotion() {
            Some(r) => {
                self.remove_piece(from, moved);
                self.put_piece(to, Piece::new(us, r).code());
            }
            None => {
                if is_castle {
                    let rank = from >> 3;
                    let kingside = (to & 7) > (from & 7);
                    let kf = (rank << 3) | if kingside { 6 } else { 2 };
                    let rf = (rank << 3) | if kingside { 5 } else { 3 };
                    undo.castled = true;
                    // Chess960: the king's destination can be the rook's
                    // square and vice versa (adjacent K+R castling swaps
                    // them), so remove both pieces first, then place both.
                    let rook_code = dest;
                    self.remove_piece(from, moved);
                    self.remove_piece(to, rook_code);
                    self.put_piece(kf, moved);
                    self.put_piece(rf, rook_code);
                } else {
                    self.move_piece(from, to, moved);
                }
            }
        }

        // Castling rights (touching king/rook squares or rook captured) —
        // derived from `castle_rook_sq` + mover role (close-gap D3, task 4.1).
        let new_castling = self.rights_raw() & self.castle_rights_after(role, us, from, to);
        if new_castling != self.rights_raw() {
            if HASH {
                self.hash ^= self.castle_rights_hash(self.rights_raw() ^ new_castling);
            }
            self.set_castling(new_castling);
        }

        // En-passant square after a double pawn push.
        self.ep = if is_pawn && to.abs_diff(from) == 16 {
            (from + to) / 2
        } else {
            NO_EP
        };
        if HASH && self.ep_relevant(self.ep, us.other()) {
            self.hash ^= zobrist::ep_key(Square(self.ep));
        }

        // Clocks.
        if is_pawn || undo.captured != EMPTY {
            self.halfmove = 0;
        } else {
            self.halfmove = self.halfmove.saturating_add(1);
        }
        if us == Color::Black {
            self.fullmove = self.fullmove.saturating_add(1);
        }

        self.set_turn(us.other());
        if HASH {
            self.hash ^= zobrist::turn_key();
        }
        // Refresh cached checkers for the new side to move (+2ns/make, D3).
        if CHECKERS {
            self.checkers = self.attackers_to(
                self.king_index(self.turn().index()),
                self.turn().other(),
                self.occupied(),
            );
        }
        undo
    }

    /// Applies `mv` without legality validation, maintaining the incremental
    /// Polyglot hash and the cached `checkers`. The default for callers that read
    /// both.
    ///
    /// A [`Move::NULL`] is dispatched onto the null-move transition, unchecked
    /// like any other move here; pair it with [`Board::unmake_null_move`].
    #[inline(always)]
    pub fn make_move_unchecked(&mut self, mv: Move) -> Undo {
        if mv.is_null() {
            debug_assert!(
                self.pass_is_legal(),
                "make_move_unchecked(Move::NULL) while in check"
            );
            return self.null_transition::<true, true>();
        }
        self.make_move_unchecked_with::<true, true>(mv)
    }

    /// Applies `mv` without legality validation, maintaining the incremental
    /// Polyglot hash but **not** the cached `checkers` — for a caller that
    /// indexes positions and never asks `in_check()`. Skips the `attackers_to`
    /// refresh the caching make pays.
    ///
    /// `zobrist()` stays correct; `in_check()` is **stale** and must not be read.
    #[inline(always)]
    pub fn make_move_hashed(&mut self, mv: Move) -> Undo {
        if mv.is_null() {
            debug_assert!(
                self.pass_is_legal(),
                "make_move_hashed(Move::NULL) while in check"
            );
            return self.null_transition::<true, false>();
        }
        self.make_move_unchecked_with::<true, false>(mv)
    }

    /// Applies `mv` without legality validation, maintaining the cached
    /// `checkers` but **not** the incremental Polyglot hash — for a caller that
    /// renders SAN and never indexes a position.
    ///
    /// `in_check()` stays correct; `zobrist()` is **stale** and must not be read.
    #[inline(always)]
    pub fn make_move_checkered(&mut self, mv: Move) -> Undo {
        if mv.is_null() {
            debug_assert!(
                self.pass_is_legal(),
                "make_move_checkered(Move::NULL) while in check"
            );
            return self.null_transition::<false, true>();
        }
        self.make_move_unchecked_with::<false, true>(mv)
    }

    /// Plays a null move (pass): the position stays, the side to move flips.
    ///
    /// Semantics mirror an ordinary move's state transition: castling rights are untouched, the
    /// en-passant square clears (any pending double push lapses), the halfmove clock advances and
    /// the fullmove number advances only after Black passes. The incremental Polyglot hash
    /// and the cached `checkers` are maintained, so [`Board::zobrist`] still equals
    /// [`Board::zobrist_full`] and [`Board::in_check`] stays branch-free.
    ///
    /// Returns [`IllegalMove`] when the side to move is in check: a null move answers no check.
    /// Unlike a normal move there is no [`Move`] to play or unmake, so this takes and returns
    /// nothing but the [`Undo`] snapshot.
    ///
    /// This is the primitive CBH null-move tokens (`0xffff` in `moves2`) decode onto: the format
    /// stores pass turns as moves, and legality of the surrounding moves is checked against the
    /// position it produces.
    #[inline(always)]
    fn make_null_move_with<const HASH: bool, const CHECKERS: bool>(
        &mut self,
    ) -> Result<Undo, IllegalMove> {
        if !self.pass_is_legal() {
            return Err(IllegalMove);
        }
        Ok(self.null_transition::<HASH, CHECKERS>())
    }

    /// Whether a pass is legal here: the side to move must not be in check.
    ///
    /// This asks the bitboards, never the cache — in every variant, not just the
    /// fast one. A caller that reached here after `play_fast` (or any other
    /// cache-free make) holds a `checkers` value that describes some earlier
    /// position, and reading it would allow a pass while the side to move is in
    /// check. The scan costs one `attackers_to` on a path taken roughly once per
    /// ten thousand plies.
    #[inline(always)]
    fn pass_is_legal(&self) -> bool {
        self.attackers_to(
            self.king_index(self.turn().index()),
            self.turn().other(),
            self.occupied(),
        ) == 0
    }

    /// The null-move state transition, with no legality test.
    ///
    /// Split out of [`Board::make_null_move_with`] so that the raw unchecked make
    /// entries can dispatch a [`Move::NULL`] onto exactly the same transition the
    /// validating entries use, instead of each re-deriving it. There is one
    /// definition of what a pass does to a board.
    #[inline(always)]
    fn null_transition<const HASH: bool, const CHECKERS: bool>(&mut self) -> Undo {
        let undo = Undo {
            hash: self.hash,
            checkers: self.checkers,
            castling: self.rights_raw(),
            ep: self.ep,
            halfmove: self.halfmove,
            fullmove: self.fullmove,
            captured: EMPTY,

            castled: false,
        };
        let us = self.turn();
        // Hash out the old en-passant contribution (relevance uses the mover's pawns, which have
        // not changed yet) before clearing it.
        if HASH && self.ep_relevant(self.ep, us) {
            self.hash ^= zobrist::ep_key(Square(self.ep));
        }
        self.ep = NO_EP;
        self.halfmove = self.halfmove.saturating_add(1);
        // A pass consumes one ply; as with ordinary moves only Black completes a fullmove.
        self.fullmove = self.fullmove.saturating_add((us == Color::Black) as u16);
        self.set_turn(us.other());
        if HASH {
            self.hash ^= zobrist::turn_key();
        }
        if CHECKERS {
            self.checkers = self.attackers_to(
                self.king_index(self.turn().index()),
                self.turn().other(),
                self.occupied(),
            );
        }
        undo
    }

    /// Plays a null move, maintaining the hash and the cached `checkers`.
    #[inline(always)]
    pub fn make_null_move(&mut self) -> Result<Undo, IllegalMove> {
        self.make_null_move_with::<true, true>()
    }

    /// Plays a null move maintaining the hash but not the cached `checkers`; the
    /// keyed-conversion counterpart of [`Board::make_move_hashed`].
    #[inline(always)]
    pub fn make_null_move_hashed(&mut self) -> Result<Undo, IllegalMove> {
        self.make_null_move_with::<true, false>()
    }

    /// Plays a null move maintaining the cached `checkers` but not the hash; the
    /// SAN counterpart of [`Board::make_move_checkered`].
    #[inline(always)]
    pub fn make_null_move_checkered(&mut self) -> Result<Undo, IllegalMove> {
        self.make_null_move_with::<false, true>()
    }

    /// Plays a null move maintaining neither the hash nor the cached `checkers` —
    /// the null-move counterpart of [`Board::play_fast`], for a walker that keeps
    /// neither cache current.
    ///
    /// The check test is computed from the bitboards rather than read from the
    /// cache: after a fast make the cache is stale, and a null move that trusted it
    /// would accept or refuse the wrong positions. `zobrist()` and `in_check()`
    /// are both stale afterwards and must not be read.
    #[inline(always)]
    pub fn make_null_move_fast(&mut self) -> Result<Undo, IllegalMove> {
        self.make_null_move_with::<false, false>()
    }

    /// Reverts the most recent null move, restoring the exact prior position.
    ///
    /// Each null must be unmade before an older one, with no ordinary moves interleaved past the
    /// matching make — exactly like `unmake_move`. Ordinary moves mutate state the null [`Undo`]
    /// does not record, so unmaking a null across an ordinary move restores the clocks, turn and
    /// hash but not the pieces.
    #[inline(always)]
    pub fn unmake_null_move(&mut self, undo: Undo) {
        self.set_turn(self.turn().other());
        self.fullmove = undo.fullmove;
        self.hash = undo.hash;
        self.checkers = undo.checkers;
        self.set_castling(undo.castling);
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
    }

    /// Slim perft path — like `ultrachess/position.rs:389` `Safe only for perft`.
    ///
    /// Skips hash and clock maintenance, but maintains checkers for the
    /// public perft lane. Private perft kernels may skip checkers too.
    /// Use full-state play/make for coherent position storage.
    /// `unmake_move_perft` must be paired with this.
    #[inline(always)]
    pub fn make_move_perft(&mut self, mv: Move) -> Undo {
        let moved = self.role_at_occupied(mv.from().0, self.turn()) + self.turn() as u8 * 6;

        self.make_move_perft_known::<true>(mv, moved)
    }

    #[inline(always)]
    fn make_move_perft_known<const CHECKERS: bool>(&mut self, mv: Move, moved: u8) -> Undo {
        let mut undo = Undo {
            hash: 0,
            checkers: self.checkers,
            castling: self.rights_raw(),
            ep: self.ep,
            halfmove: 0,
            fullmove: 0,
            captured: EMPTY,

            castled: false,
        };
        let from = mv.from().0;
        let to = mv.to().0;
        let us = self.turn();
        let them = us.other();

        debug_assert_ne!(moved, EMPTY, "make_move_perft on empty square");
        let role = moved % 6;
        let is_pawn = role == Role::Pawn as u8;
        let diag = from & 7 != to & 7;

        if mv.promotion().is_none()
            && self.occ[us.index()] & bit(to) == 0
            && !(is_pawn && diag && self.occupied() & bit(to) == 0)
        {
            let ui = us.index();
            let ti = them.index();
            if self.occ[ti] & bit(to) != 0 {
                let cap = self.piece_code_at_color(to, them);
                undo.captured = cap;
                self.bb_remove(ti, (cap % 6) as usize, bit(to));
                self.occ[ti] &= !bit(to);
            }
            let delta = bit(from) ^ bit(to);

            self.bb_toggle(ui, role as usize, delta);

            self.occ[ui] ^= delta;
            if role == Role::King as u8 {
                self.set_king_index(ui, to);
            }
            if self.rights_raw() != 0 {
                self.set_castling(
                    self.rights_raw() & (self.castle_rights_after(role, us, from, to)),
                );
            }
            self.ep = if is_pawn && to.abs_diff(from) == 16 {
                (from + to) / 2
            } else {
                NO_EP
            };
            self.set_turn(them);
            if CHECKERS {
                self.checkers = self.attackers_to(self.king_index(ti), us, self.occupied());
            }
            return undo;
        }

        // Castling encoded king-from → rook-square — fast dest.
        let dest = if self.occ[us.index()] & bit(to) != 0 {
            self.piece_code_at_color(to, us)
        } else if self.occ[them.index()] & bit(to) != 0 {
            self.piece_code_at_color(to, them)
        } else {
            EMPTY
        };
        let is_castle = role == Role::King as u8
            && dest != EMPTY
            && dest % 6 == Role::Rook as u8
            && (dest / 6) == us as u8;

        // Captures (including en passant onto an empty square) — without hash.
        let mut captured_sq = to;
        if is_pawn && diag && dest == EMPTY {
            captured_sq = if us == Color::White { to - 8 } else { to + 8 };
        }
        if !is_castle && captured_sq != from {
            if captured_sq != to {
                let cap = self.pawn_code_at(captured_sq, them);
                if cap != EMPTY {
                    undo.captured = cap;
                    let color = (cap / 6) as usize;
                    let role_idx = (cap % 6) as usize;
                    let b = bit(captured_sq);
                    self.bb_remove(color, role_idx, b);
                    self.occ[color] &= !b;
                }
            } else if dest != EMPTY {
                undo.captured = dest;
                let color = (dest / 6) as usize;
                let role_idx = (dest % 6) as usize;
                let b = bit(to);
                self.bb_remove(color, role_idx, b);
                self.occ[color] &= !b;
            }
        }

        // Move the piece (promotion and castling rook relocation) — without hash.
        match mv.promotion() {
            Some(r) => {
                // Remove from
                {
                    let color = (moved / 6) as usize;
                    let role_idx = (moved % 6) as usize;
                    let b = bit(from);
                    self.bb_remove(color, role_idx, b);
                    self.occ[color] &= !b;
                    if role_idx == Role::King.index() {
                        // king_sq updated via put below
                    }
                }
                let code = Piece::new(us, r).code();
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(to);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
                if role_idx == Role::King.index() {
                    self.set_king_index(color, to);
                }
            }
            None => {
                if is_castle {
                    let rank = from >> 3;
                    let kingside = (to & 7) > (from & 7);
                    let kf = (rank << 3) | if kingside { 6 } else { 2 };
                    let rf = (rank << 3) | if kingside { 5 } else { 3 };
                    undo.castled = true;
                    let rook_code = dest;
                    // Remove both without hash.
                    for sq_code in [(from, moved), (to, rook_code)] {
                        let (sq, code) = sq_code;
                        let color = (code / 6) as usize;
                        let role_idx = (code % 6) as usize;
                        let b = bit(sq);
                        self.bb_remove(color, role_idx, b);
                        self.occ[color] &= !b;
                    }
                    // Place both without hash.
                    for sq_code in [(kf, moved), (rf, rook_code)] {
                        let (sq, code) = sq_code;
                        let color = (code / 6) as usize;
                        let role_idx = (code % 6) as usize;
                        let b = bit(sq);
                        self.bb_add(color, role_idx, b);
                        self.occ[color] |= b;
                        if role_idx == Role::King.index() {
                            self.set_king_index(color, sq);
                        }
                    }
                } else {
                    // Normal move without hash — manual move_piece without hash.
                    let color = (moved / 6) as usize;
                    let role_idx = (moved % 6) as usize;
                    let b_from = bit(from);
                    let b_to = bit(to);

                    {
                        let delta = b_from ^ b_to;
                        self.bb_toggle(color, role_idx, delta);
                        self.occ[color] ^= delta;
                    }

                    if role_idx == Role::King.index() {
                        self.set_king_index(color, to);
                    }
                }
            }
        }

        // Castling rights (without hash) — derived mask (close-gap D3, 4.1).
        self.set_castling(self.rights_raw() & (self.castle_rights_after(role, us, from, to)));

        // En-passant square after a double pawn push (without hash relevance calc).
        self.ep = if is_pawn && to.abs_diff(from) == 16 {
            (from + to) / 2
        } else {
            NO_EP
        };

        // Turn flip (without hash) — but keep `checkers` cached so movegen can use
        // `self.checkers` instead of recomputing `attackers_to` per node (saves ~20ns).
        self.set_turn(us.other());
        if CHECKERS {
            self.checkers = self.attackers_to(
                self.king_index(self.turn().index()),
                self.turn().other(),
                self.occupied(),
            );
        }
        undo
    }

    /// Reverts a perft slim move (paired with `make_move_perft`).
    #[inline(always)]
    pub fn unmake_move_perft(&mut self, mv: Move, undo: Undo) {
        debug_assert!(
            !mv.is_null(),
            "unmake_move_perft(Move::NULL): a pass pairs with unmake_null_move"
        );
        let us = self.turn().other(); // mover
        self.set_turn(us);
        self.checkers = undo.checkers;
        let from = mv.from().0;
        let to = mv.to().0;

        if undo.castled {
            debug_assert_ne!(to, from, "castling move with from == to");
            let rank = from >> 3;
            let kingside = (to & 7) > (from & 7);
            let kf = (rank << 3) | if kingside { 6 } else { 2 };
            let rf = (rank << 3) | if kingside { 5 } else { 3 };
            let king_code = self.piece_code_at_color(kf, us);
            let rook_code = self.piece_code_at_color(rf, us);
            debug_assert_eq!(king_code % 6, Role::King as u8);
            debug_assert_eq!(rook_code % 6, Role::Rook as u8);
            for sq_code in [(kf, king_code), (rf, rook_code)] {
                let (sq, code) = sq_code;
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(sq);
                self.bb_remove(color, role_idx, b);
                self.occ[color] &= !b;
            }
            for sq_code in [(from, king_code), (to, rook_code)] {
                let (sq, code) = sq_code;
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(sq);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
                if role_idx == Role::King.index() {
                    self.set_king_index(color, sq);
                }
            }
            self.set_castling(undo.castling);
            self.ep = undo.ep;
            return;
        }

        let moved = self.piece_code_at_color(to, us);
        debug_assert_ne!(moved, EMPTY, "unmake_move_perft on empty destination");
        // Remove to without hash.
        {
            let color = (moved / 6) as usize;
            let role_idx = (moved % 6) as usize;
            let b = bit(to);
            self.bb_remove(color, role_idx, b);
            self.occ[color] &= !b;
        }
        match mv.promotion() {
            Some(_) => {
                let code = Piece::new(us, Role::Pawn).code();
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(from);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
            }
            None => {
                let color = (moved / 6) as usize;
                let role_idx = (moved % 6) as usize;
                let b = bit(from);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
                if role_idx == Role::King.index() {
                    self.set_king_index(color, from);
                }
                // Undo standard castling rook relocation (king-from→rook-square encoding
                // already handled via castled flag; remaining O-O rook hop is standard geometry
                // for legacy compatibility — not used for Chess960 castle words, which use
                // the castled path above).
                if moved % 6 == Role::King as u8 && (to & 7).abs_diff(from & 7) == 2 {
                    let (rfrom, rto) = match to {
                        6 => (5, 7),
                        2 => (3, 0),
                        62 => (61, 63),
                        _ => (59, 56),
                    };
                    let rook = self.piece_code_at_color(rfrom, us);
                    if rook != EMPTY {
                        let color = (rook / 6) as usize;
                        let role_idx = (rook % 6) as usize;
                        let b_from = bit(rfrom);
                        let b_to = bit(rto);
                        self.bb_remove(color, role_idx, b_from);
                        self.bb_add(color, role_idx, b_to);
                        self.occ[color] &= !b_from;
                        self.occ[color] |= b_to;
                    }
                }
            }
        }
        if undo.captured != EMPTY {
            let ep_capture = moved % 6 == Role::Pawn as u8
                && from & 7 != to & 7
                && undo.ep != crate::types::NO_EP
                && to == undo.ep;
            let cap_sq = if ep_capture {
                if us == Color::White {
                    to - 8
                } else {
                    to + 8
                }
            } else {
                to
            };
            let code = undo.captured;
            let color = (code / 6) as usize;
            let role_idx = (code % 6) as usize;
            let b = bit(cap_sq);
            self.bb_add(color, role_idx, b);
            self.occ[color] |= b;
        }
        self.set_castling(undo.castling);
        self.ep = undo.ep;
    }

    /// Reverts the most recent move, restoring the exact prior position.
    pub fn unmake_move(&mut self, mv: Move, undo: Undo) {
        // A pass pairs with `unmake_null_move`. Round-tripping a null word through
        // here would decode `0xffff` as h1h1 — a layout coincidence, not a
        // contract — and would restore the turn but not the fullmove number the
        // pass advanced.
        debug_assert!(
            !mv.is_null(),
            "unmake_move(Move::NULL): a pass pairs with unmake_null_move"
        );
        let us = self.turn().other(); // the mover
        self.set_turn(us);
        self.fullmove = undo.fullmove;
        let from = mv.from().0;
        let to = mv.to().0;

        if undo.castled {
            // Reverse castling (king-from → rook-square encoding): the king
            // now stands on its final square and the rook on `rf`; `to` is
            // the rook's original square.
            debug_assert_ne!(to, from, "castling move with from == to");
            let rank = from >> 3;
            let kingside = (to & 7) > (from & 7);
            let kf = (rank << 3) | if kingside { 6 } else { 2 };
            let rf = (rank << 3) | if kingside { 5 } else { 3 };
            let king_code = self.piece_code_at_color(kf, us);
            let rook_code = self.piece_code_at_color(rf, us);
            debug_assert_eq!(king_code % 6, Role::King as u8);
            debug_assert_eq!(rook_code % 6, Role::Rook as u8);
            // Remove both, then place both (swap-safe, mirrors make_move).
            self.remove_piece(kf, king_code);
            self.remove_piece(rf, rook_code);
            self.put_piece(from, king_code);
            self.put_piece(to, rook_code);
            self.hash = undo.hash;
            self.checkers = undo.checkers;
            self.set_castling(undo.castling);
            self.ep = undo.ep;
            self.halfmove = undo.halfmove;
            return;
        }

        let moved = self.piece_code_at_color(to, us);
        debug_assert_ne!(moved, EMPTY, "unmake_move on empty destination");

        if mv.promotion().is_none()
            && !(moved % 6 == Role::King as u8 && (to & 7).abs_diff(from & 7) == 2)
        {
            let ui = us.index();
            let role = (moved % 6) as usize;
            let delta = bit(from) ^ bit(to);

            self.bb_toggle(ui, role, delta);

            self.occ[ui] ^= delta;
            if role == Role::King.index() {
                self.set_king_index(ui, from);
            }
            if undo.captured != EMPTY {
                let ep = role == Role::Pawn.index()
                    && from & 7 != to & 7
                    && undo.ep != NO_EP
                    && to == undo.ep;
                let sq = if ep {
                    if us == Color::White {
                        to - 8
                    } else {
                        to + 8
                    }
                } else {
                    to
                };
                self.put_piece_no_hash(sq, undo.captured);
            }
            self.hash = undo.hash;
            self.checkers = undo.checkers;
            self.set_castling(undo.castling);
            self.ep = undo.ep;
            self.halfmove = undo.halfmove;
            return;
        }
        self.remove_piece(to, moved);
        match mv.promotion() {
            Some(_) => self.put_piece(from, Piece::new(us, Role::Pawn).code()),
            None => {
                self.put_piece(from, moved);
                if moved % 6 == Role::King as u8 && (to & 7).abs_diff(from & 7) == 2 {
                    let (rfrom, rto) = match to {
                        6 => (5, 7),
                        2 => (3, 0),
                        62 => (61, 63),
                        _ => (59, 56),
                    };
                    let rook = self.piece_code_at_color(rfrom, us);
                    self.move_piece(rfrom, rto, rook);
                }
            }
        }
        if undo.captured != EMPTY {
            // En passant is the only capture where the captured pawn is not on
            // `to`: exactly when the destination equals the pre-move ep square.
            let ep_capture = moved % 6 == Role::Pawn as u8
                && from & 7 != to & 7
                && undo.ep != crate::types::NO_EP
                && to == undo.ep;
            let cap_sq = if ep_capture {
                if us == Color::White {
                    to - 8
                } else {
                    to + 8
                }
            } else {
                to
            };
            self.put_piece(cap_sq, undo.captured);
        }
        self.hash = undo.hash;
        self.checkers = undo.checkers;
        self.set_castling(undo.castling);
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
    }

    /// Validates `mv` against pseudo-legal geometry, applies it, and then
    /// confirms the mover's king is safe; rolls back and reports
    /// [`IllegalMove`] otherwise. This is the safe public entry point.
    ///
    /// A [`Move::NULL`] passes: it is legal exactly when the side to move is not
    /// in check, and pairs with [`Board::unmake_null_move`].
    pub fn play(&mut self, mv: Move) -> Result<Undo, IllegalMove> {
        if mv.is_null() {
            return self.make_null_move();
        }

        {
            let code = self.piece_code_at_color(mv.from().0, self.turn());
            if !self.is_pseudo_legal_with_code(mv, code) {
                return Err(IllegalMove);
            }

            if let Some(safe) = self.king_safe_hypothetical_role(mv, code % 6) {
                return if safe {
                    Ok(self.make_move_hinted::<true, true, true>(mv, code))
                } else {
                    Err(IllegalMove)
                };
            }
            let undo = self.make_move_hinted::<true, true, true>(mv, code);
            let mover = self.turn().other();
            if self.attackers_to(self.king_index(mover.index()), self.turn(), self.occupied()) != 0
            {
                self.unmake_move(mv, undo);
                return Err(IllegalMove);
            }
            return Ok(undo);
        }
    }
    /// Applies `mv` without incremental Zobrist hash updates or checkers calculation.
    /// Clocks, turn, castling rights, en-passant, piece bitboards, and king safety
    /// validation are fully maintained.
    ///
    /// Returns the [`Undo`] needed by `unmake_move_fast`.
    ///
    /// A [`Move::NULL`] is dispatched onto the null-move transition.
    #[inline(always)]
    pub fn make_move_fast(&mut self, mv: Move) -> Undo {
        if mv.is_null() {
            debug_assert!(
                self.pass_is_legal(),
                "make_move_fast(Move::NULL) while in check"
            );
            return self.null_transition::<false, false>();
        }
        let mut undo = Undo {
            hash: 0,
            checkers: 0,
            castling: self.rights_raw(),
            ep: self.ep,
            halfmove: self.halfmove,
            fullmove: self.fullmove,
            captured: EMPTY,

            castled: false,
        };
        let from = mv.from().0;
        let to = mv.to().0;
        let us = self.turn();
        let them = us.other();
        let moved = self.piece_code_at_color(from, us);

        debug_assert_ne!(moved, EMPTY, "make_move_fast on empty square");
        let role = moved % 6;
        let is_pawn = role == Role::Pawn as u8;
        let diag = from & 7 != to & 7;

        // Castling encoded king-from → rook-square — fast dest.
        let dest = if self.occ[us.index()] & bit(to) != 0 {
            self.piece_code_at_color(to, us)
        } else if self.occ[them.index()] & bit(to) != 0 {
            self.piece_code_at_color(to, them)
        } else {
            EMPTY
        };
        let is_castle = role == Role::King as u8
            && dest != EMPTY
            && dest % 6 == Role::Rook as u8
            && (dest / 6) == us as u8;

        // Captures (including en passant onto an empty square) — without hash.
        let mut captured_sq = to;
        if is_pawn && diag && dest == EMPTY {
            captured_sq = if us == Color::White { to - 8 } else { to + 8 };
        }
        if !is_castle && captured_sq != from {
            if captured_sq != to {
                let cap = self.pawn_code_at(captured_sq, them);
                if cap != EMPTY {
                    undo.captured = cap;
                    let color = (cap / 6) as usize;
                    let role_idx = (cap % 6) as usize;
                    let b = bit(captured_sq);
                    self.bb_remove(color, role_idx, b);
                    self.occ[color] &= !b;
                }
            } else if dest != EMPTY {
                undo.captured = dest;
                let color = (dest / 6) as usize;
                let role_idx = (dest % 6) as usize;
                let b = bit(to);
                self.bb_remove(color, role_idx, b);
                self.occ[color] &= !b;
            }
        }

        // Move the piece (promotion and castling rook relocation) — without hash.
        match mv.promotion() {
            Some(r) => {
                let color = (moved / 6) as usize;
                let role_idx = (moved % 6) as usize;
                let b = bit(from);
                self.bb_remove(color, role_idx, b);
                self.occ[color] &= !b;

                let code = Piece::new(us, r).code();
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(to);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
                if role_idx == Role::King.index() {
                    self.set_king_index(color, to);
                }
            }
            None => {
                if is_castle {
                    let rank = from >> 3;
                    let kingside = (to & 7) > (from & 7);
                    let kf = (rank << 3) | if kingside { 6 } else { 2 };
                    let rf = (rank << 3) | if kingside { 5 } else { 3 };
                    undo.castled = true;
                    let rook_code = dest;
                    for sq_code in [(from, moved), (to, rook_code)] {
                        let (sq, code) = sq_code;
                        let color = (code / 6) as usize;
                        let role_idx = (code % 6) as usize;
                        let b = bit(sq);
                        self.bb_remove(color, role_idx, b);
                        self.occ[color] &= !b;
                    }
                    for sq_code in [(kf, moved), (rf, rook_code)] {
                        let (sq, code) = sq_code;
                        let color = (code / 6) as usize;
                        let role_idx = (code % 6) as usize;
                        let b = bit(sq);
                        self.bb_add(color, role_idx, b);
                        self.occ[color] |= b;
                        if role_idx == Role::King.index() {
                            self.set_king_index(color, sq);
                        }
                    }
                } else {
                    let color = (moved / 6) as usize;
                    let role_idx = (moved % 6) as usize;
                    let b_from = bit(from);
                    let b_to = bit(to);

                    {
                        let delta = b_from ^ b_to;
                        self.bb_toggle(color, role_idx, delta);
                        self.occ[color] ^= delta;
                    }

                    if role_idx == Role::King.index() {
                        self.set_king_index(color, to);
                    }
                }
            }
        }

        self.set_castling(self.rights_raw() & (self.castle_rights_after(role, us, from, to)));

        self.ep = if is_pawn && to.abs_diff(from) == 16 {
            (from + to) / 2
        } else {
            NO_EP
        };

        if is_pawn || undo.captured != EMPTY {
            self.halfmove = 0;
        } else {
            self.halfmove = self.halfmove.saturating_add(1);
        }
        if us == Color::Black {
            self.fullmove = self.fullmove.saturating_add(1);
        }

        self.set_turn(us.other());
        undo
    }

    #[cfg(feature = "replay-foundation")]
    #[allow(dead_code)]
    #[inline(always)]
    fn certified_role_at<const PLANES: bool>(&self, sq: u8, side: Color) -> usize {
        if !PLANES {
            return self.role_at_occupied(sq, side) as usize;
        }
        let b = bit(sq);
        debug_assert_ne!(self.occ[side.index()] & b, 0);
        let p = &self.roles;
        usize::from((p[1] | p[3] | p[5]) & b != 0)
            | (usize::from((p[2] | p[3]) & b != 0) << 1)
            | (usize::from((p[4] | p[5]) & b != 0) << 2)
    }

    #[cfg(feature = "replay-foundation")]
    #[allow(dead_code)]
    #[inline(always)]
    // Internal ordinary state-update fragment; caller has already resolved
    // legality, mover, capture removal and special-move dispatch.
    fn update_ordinary_state(
        &mut self,
        side: Color,
        from: Square,
        to: Square,
        role: usize,
        enemy: u64,
    ) {
        let them = side.other();
        let ui = side.index();
        let f = bit(from.0);
        let t = bit(to.0);
        let pawn = role == Role::Pawn.index();
        self.bb_toggle(ui, role, f ^ t);
        self.occ[ui] ^= f ^ t;
        if role == Role::King.index() {
            self.set_king_index(ui, to.0);
        }
        if self.rights_raw() != 0 {
            self.set_castling(
                self.rights_raw() & self.castle_rights_after(role as u8, side, from.0, to.0),
            );
        }
        self.ep = if pawn && from.0.abs_diff(to.0) == 16 {
            (from.0 + to.0) / 2
        } else {
            NO_EP
        };
        self.halfmove = if pawn || enemy != 0 {
            0
        } else {
            self.halfmove.saturating_add(1)
        };
        self.fullmove = self.fullmove.saturating_add((side == Color::Black) as u16);
        self.set_turn(them);
    }

    // Independent D01: ordinary certified transition with one role lookup per
    // occupied endpoint. Exceptional actions use the independent cold transition.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn independent_forward<const EVENT: bool>(
        &mut self, mv: Move,
    ) -> Option<crate::move_event::MoveEvent> {
        let side = self.turn();
        let from = mv.from();
        let to = mv.to();
        if mv.is_null() || mv.word() >> 12 != 0 || self.occ[side.index()] & bit(to.0) != 0 {
            return self.independent_exception::<EVENT>(mv);
        }
        let role = self.certified_role_at::<true>(from.0, side);
        let enemy = self.occ[side.other().index()] & bit(to.0);
        if role == Role::Pawn.index() && from.file() != to.file() && enemy == 0 {
            return self.independent_exception::<EVENT>(mv);
        }
        self.independent_ordinary::<EVENT>(mv, side, role, enemy)
    }

    // D10: transient role directory for repeatedly observed certified streams.
    // Empty cells deliberately have no semantic value. Only a certified mover
    // or an occupied destination may be read. Board representation is unchanged.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn independent_role_directory(&self) -> [Role;64] {
        const ROLES: [Role;6] = [Role::Pawn,Role::Knight,Role::Bishop,Role::Rook,Role::Queen,Role::King];
        let mut directory = [Role::Pawn;64];
        for (i, &plane) in self.roles.iter().enumerate().skip(1) {
            let mut bits = plane;
            while bits != 0 {
                directory[pop_lsb(&mut bits) as usize] = ROLES[i];
            }
        }
        directory
    }

    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn independent_directory_forward<const EVENT:bool>(
        &mut self, mv:Move, directory:&mut [Role;64],
    ) -> Option<crate::move_event::MoveEvent> {
        use crate::move_event::{MoveEvent,MoveAction,CapturedPiece};
        let side=self.turn();
        let from=mv.from();
        let to=mv.to();
        let role=directory[from.index()];
        let target=bit(to.0);
        let enemy=self.occ[side.other().index()] & target;
        if mv.word() >> 12 != 0 || self.occ[side.index()] & target != 0 ||
            (role==Role::Pawn && from.file()!=to.file() && enemy==0) {
            return self.independent_directory_exception::<EVENT>(mv,directory);
        }
        let captured=if enemy!=0 {
            let victim=directory[to.index()];
            self.roles[victim.index()] &= !enemy;
            self.occ[side.other().index()] &= !enemy;
            if EVENT {Some(CapturedPiece{square:to,piece:Piece::new(side.other(),victim)})}else{None}
        }else{None};
        directory[to.index()]=role;
        self.update_ordinary_state(side,from,to,role.index(),enemy);
        if EVENT {
            Some(MoveEvent{side,encoded:mv,action:MoveAction::Piece{
                mover:Piece::new(side,role),from,to,resulting_role:role,captured,castle_rook:None}})
        }else{None}
    }

    #[cfg(feature = "replay-foundation")]
    #[cold]
    #[inline(never)]
    fn independent_directory_exception<const EVENT:bool>(
        &mut self,mv:Move,directory:&mut [Role;64],
    )->Option<crate::move_event::MoveEvent>{
        // D11: only occupied cells have meaning. Update the resulting
        // destinations, including overlapping castling; vacated cells need
        // no write because certified moves cannot read them as occupants.
        let from=mv.from();
        let to=mv.to();
        let castle=!mv.is_null() && self.occ[self.turn().index()] & bit(to.0)!=0;
        let event=self.independent_exception::<EVENT>(mv);
        if !mv.is_null() {
            if castle {
                let kingside=to.file()>from.file();
                let k=Square::from_coords(if kingside{6}else{2},from.rank());
                let r=Square::from_coords(if kingside{5}else{3},from.rank());
                directory[k.index()]=Role::King;
                directory[r.index()]=Role::Rook;
            }else{
                directory[to.index()]=mv.promotion().unwrap_or(Role::Pawn);
            }
        }
        event
    }

    // D05: all certified exceptional moves produce their facts directly from
    // the same relocation/capture masks used for mutation.
    #[cfg(feature = "replay-foundation")]
    #[cold]
    #[inline(never)]
    fn independent_exception<const EVENT: bool>(
        &mut self, mv: Move,
    ) -> Option<crate::move_event::MoveEvent> {
        use crate::move_event::{CapturedPiece, MoveAction, MoveEvent, RookMove};
        const ROLES: [Role; 6] = [Role::Pawn, Role::Knight, Role::Bishop,
            Role::Rook, Role::Queen, Role::King];
        let side = self.turn();
        let them = side.other();
        if mv.is_null() {
            self.null_transition::<false, false>();
            return if EVENT { Some(MoveEvent { side, encoded: mv, action: MoveAction::Null }) } else { None };
        }
        let from = mv.from();
        let encoded_to = mv.to();
        let f = bit(from.0);
        let t = bit(encoded_to.0);
        if self.occ[side.index()] & t != 0 {
            // The certified word is king-to-rook. Independent XOR deltas
            // handle stationary and swapping king/rook without write ordering.
            let kingside = encoded_to.file() > from.file();
            let k = Square::from_coords(if kingside { 6 } else { 2 }, from.rank());
            let r = Square::from_coords(if kingside { 5 } else { 3 }, from.rank());
            let kb = bit(k.0);
            let rb = bit(r.0);
            self.roles[Role::King.index()] ^= f ^ kb;
            self.roles[Role::Rook.index()] ^= t ^ rb;
            self.occ[side.index()] ^= (f | t) ^ (kb | rb);
            self.set_king_index(side.index(), k.0);
            self.set_castling(self.rights_raw() & self.castle_rights_after(Role::King as u8, side, from.0, encoded_to.0));
            self.ep = NO_EP;
            self.halfmove = self.halfmove.saturating_add(1);
            self.fullmove = self.fullmove.saturating_add((side == Color::Black) as u16);
            self.set_turn(them);
            return if EVENT {
                Some(MoveEvent { side, encoded: mv, action: MoveAction::Piece {
                    mover: Piece::new(side, Role::King), from, to: k,
                    resulting_role: Role::King, captured: None,
                    castle_rook: Some(RookMove { from: encoded_to, to: r }),
                }})
            } else { None };
        }
        // Remaining certified exceptions are promotion or en passant. The
        // moving piece is necessarily a pawn; the EP victim is necessarily a pawn.
        let promo = mv.promotion();
        let (victim_sq, victim_role) = if promo.is_none() {
            (Square(if side == Color::White { encoded_to.0 - 8 } else { encoded_to.0 + 8 }), Some(Role::Pawn))
        } else if self.occ[them.index()] & t != 0 {
            (encoded_to, Some(ROLES[self.certified_role_at::<true>(encoded_to.0, them)]))
        } else { (encoded_to, None) };
        let mut captured_mask = 0;
        if let Some(role) = victim_role {
            captured_mask = bit(victim_sq.0);
            self.roles[role.index()] &= !captured_mask;
            self.occ[them.index()] &= !captured_mask;
        }
        self.update_ordinary_state(side, from, encoded_to, Role::Pawn.index(), captured_mask);
        if let Some(role) = promo {
            self.roles[Role::Pawn.index()] &= !t;
            self.roles[role.index()] |= t;
        }
        if EVENT {
            Some(MoveEvent { side, encoded: mv, action: MoveAction::Piece {
                mover: Piece::new(side, Role::Pawn), from, to: encoded_to,
                resulting_role: promo.unwrap_or(Role::Pawn),
                captured: victim_role.map(|role| CapturedPiece { square: victim_sq, piece: Piece::new(them, role) }),
                castle_rook: None,
            }})
        } else { None }
    }

    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    fn independent_ordinary<const EVENT: bool>(
        &mut self, mv: Move, side: Color, role: usize, enemy: u64,
    ) -> Option<crate::move_event::MoveEvent> {
        use crate::move_event::{CapturedPiece, MoveAction, MoveEvent};
        const ROLES: [Role; 6] = [Role::Pawn, Role::Knight, Role::Bishop,
            Role::Rook, Role::Queen, Role::King];
        let from = mv.from();
        let to = mv.to();
        let them = side.other();
        let captured = if enemy != 0 {
            if EVENT {
                let victim = self.certified_role_at::<true>(to.0, them);
                self.roles[victim] &= !enemy;
                self.occ[them.index()] &= !enemy;
                Some(CapturedPiece { square: to, piece: Piece::new(them, ROLES[victim]) })
            } else {
                // D06B: clearing all six role planes avoids a victim lookup
                // when no event is requested.
                for plane in &mut self.roles { *plane &= !enemy; }
                self.occ[them.index()] &= !enemy;
                None
            }
        } else { None };
        self.update_ordinary_state(side, from, to, role, enemy);
        if EVENT {
            Some(MoveEvent { side, encoded: mv, action: MoveAction::Piece {
                mover: Piece::new(side, ROLES[role]), from, to,
                resulting_role: ROLES[role], captured, castle_rook: None,
            } })
        } else { None }
    }

    // D08: a single requested destination needs only its alignment and
    // intervening occupancy, not generation of every slider destination.
    // Called only after source, destination, and promotion framing checks.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    fn independent_ordinary_geometry(
        &self, side: Color, from: Square, to: Square, role: usize,
        occupied: u64, enemy: u64,
    ) -> bool {
        let f = from.index();
        let target = bit(to.0);
        if role == 0 {
                let white = side == Color::White;
                if to.rank() == if white {7} else {0} { return false; }
                if from.file() != to.file() {
                    return enemy != 0 && PAWN_ATT[side.index()][f] & target != 0;
                }
                if enemy != 0 { return false; }
                let distance = to.0 as i16 - from.0 as i16;
                let push = if white {8} else {-8};
                distance == push || (distance == 2*push
                    && from.rank() == if white {1} else {6}
                    && occupied & bit((from.0 + to.0)/2) == 0)
            } else {
            const GEOMETRY: [[u8; 64]; 64] = {
                let mut out = [[0u8; 64]; 64];
                let mut f = 0;
                while f < 64 {
                    let mut t = 0;
                    while t < 64 {
                        let b = 1u64 << t;
                        let diagonal = crate::bitboard::EMPTY_BISHOP_RAYS[f] & b != 0;
                        let straight = crate::bitboard::EMPTY_ROOK_RAYS[f] & b != 0;
                        out[f][t] = ((KNIGHT_ATT[f] & b != 0) as u8) << 1
                            | (diagonal as u8) << 2
                            | (straight as u8) << 3
                            | ((diagonal || straight) as u8) << 4
                            | ((KING_ATT[f] & b != 0) as u8) << 5;
                        t += 1;
                    }
                    f += 1;
                }
                out
            };
            GEOMETRY[f][to.index()] & (1u8 << role) != 0
                && (!(2..=4).contains(&role)
                    || crate::bitboard::between_for_geometry(f, to.index()) & occupied == 0)
        }
    }

    // D09A: factor the surviving enemy occupancy once for all roles.
    // For a single king square, only aligned enemy sliders can attack.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    fn independent_king_attacked(
        &self, king: u8, side: Color, occupied: u64, removed: u64,
    ) -> bool {
        let k = king as usize;
        let enemy = self.occ[side.other().index()] & !removed;
        let p = &self.roles;
        if ((PAWN_ATT[side.index()][k] & p[0])
            | (KNIGHT_ATT[k] & p[1])
            | (KING_ATT[k] & p[5])) & enemy != 0 {
            return true;
        }
        let mut candidates = (((p[2] | p[4]) & crate::bitboard::EMPTY_BISHOP_RAYS[k])
            | ((p[3] | p[4]) & crate::bitboard::EMPTY_ROOK_RAYS[k])) & enemy;
        while candidates != 0 {
            let sq = pop_lsb(&mut candidates);
            if crate::bitboard::between_for_geometry(k, sq as usize) & occupied == 0 {
                return true;
            }
        }
        false
    }

    // D04: observation policy is compile-time. Validate source occupancy
    // before using the admitted occupied-square role decoder.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn independent_checked<const EVENT: bool>(
        &mut self, mv: Move,
    ) -> Result<Option<crate::move_event::MoveEvent>, IllegalMove> {
        let side = self.turn();
        let from = mv.from();
        let to = mv.to();
        if mv.is_null() || mv.word() >> 12 != 0 || self.occ[side.index()] & bit(to.0) != 0 {
            return self.independent_checked_exception::<EVENT>(mv);
        }
        if self.occ[side.index()] & bit(from.0) == 0 || to == self.king_square(side.other()) {
            return Err(IllegalMove);
        }
        let role = if EVENT {
            self.role_at_occupied(from.0, side) as usize
        } else {
            self.certified_role_at::<true>(from.0, side)
        };
        let enemy = self.occ[side.other().index()] & bit(to.0);
        if role == Role::Pawn.index() && from.file() != to.file() && enemy == 0 {
            return self.independent_checked_exception::<EVENT>(mv);
        }
        let before = self.occupied();
        if !self.independent_ordinary_geometry(side, from, to, role, before, enemy) {
            return Err(IllegalMove);
        }
        // D06A: all exceptional geometry has already been excluded.
        // Reuse the known victim mask and avoid rediscovering EP/castling.
        let king = if role == Role::King.index() { to.0 } else { self.king_index(side.index()) };
        let occupied = (before & !bit(from.0)) | bit(to.0);
        let attacked = if EVENT {
            self.independent_king_attacked(king, side, occupied, enemy)
        } else {
            self.attacked_except(king, side.other(), occupied, enemy)
        };
        if attacked { return Err(IllegalMove); }
        Ok(self.independent_ordinary::<EVENT>(mv, side, role, enemy))
    }

    // D18 experiment: maintain a transient directory across checked replay.
    // Source occupancy and destination legality are verified before any mutation.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn independent_checked_directory<const EVENT: bool>(
        &mut self, mv: Move, directory: &mut [Role;64],
    ) -> Result<Option<crate::move_event::MoveEvent>, IllegalMove> {
        let side = self.turn();
        let from = mv.from();
        let to = mv.to();
        if mv.is_null() || mv.word() >> 12 != 0 || self.occ[side.index()] & bit(to.0) != 0 {
            let result = self.independent_checked_exception::<EVENT>(mv)?;
            *directory = self.independent_role_directory();
            return Ok(result);
        }
        if self.occ[side.index()] & bit(from.0) == 0 || to == self.king_square(side.other()) {
            return Err(IllegalMove);
        }
        let role = directory[from.index()].index();
        let enemy = self.occ[side.other().index()] & bit(to.0);
        if role == Role::Pawn.index() && from.file() != to.file() && enemy == 0 {
            let result = self.independent_checked_exception::<EVENT>(mv)?;
            *directory = self.independent_role_directory();
            return Ok(result);
        }
        let before = self.occupied();
        if !self.independent_ordinary_geometry(side, from, to, role, before, enemy) {
            return Err(IllegalMove);
        }
        // D06A: all exceptional geometry has already been excluded.
        // Reuse the known victim mask and avoid rediscovering EP/castling.
        let king = if role == Role::King.index() { to.0 } else { self.king_index(side.index()) };
        let occupied = (before & !bit(from.0)) | bit(to.0);
        let attacked = if EVENT {
            self.independent_king_attacked(king, side, occupied, enemy)
        } else {
            self.attacked_except(king, side.other(), occupied, enemy)
        };
        if attacked { return Err(IllegalMove); }
        use crate::move_event::{MoveEvent,MoveAction,CapturedPiece};
        let mover=directory[from.index()];
        let result = {
        let captured=if enemy!=0 {
            let victim=directory[to.index()];
            self.roles[victim.index()] &= !enemy;
            self.occ[side.other().index()] &= !enemy;
            if EVENT {Some(CapturedPiece{square:to,piece:Piece::new(side.other(),victim)})}else{None}
        }else{None};
        directory[to.index()]=mover;
        self.update_ordinary_state(side,from,to,role,enemy);
        if EVENT {
            Some(MoveEvent{side,encoded:mv,action:MoveAction::Piece{
                mover:Piece::new(side,mover),from,to,resulting_role:mover,captured,castle_rook:None}})
        }else{None}
        };
        Ok(result)
    }

    #[cfg(feature = "replay-foundation")]
    #[cold]
    #[inline(never)]
    fn independent_checked_exception<const EVENT: bool>(
        &mut self, mv: Move,
    ) -> Result<Option<crate::move_event::MoveEvent>, IllegalMove> {
        let side = self.turn();
        if mv.is_null() {
            if !self.pass_is_legal() { return Err(IllegalMove); }
            return Ok(self.independent_exception::<EVENT>(mv));
        }
        if mv.to() == self.king_square(side.other()) { return Err(IllegalMove); }
        let code = self.piece_code_at_color(mv.from().0, side);
        if !self.is_pseudo_legal_with_code(mv, code) { return Err(IllegalMove); }
        match self.king_safe_hypothetical_role(mv, code % 6) {
            Some(true) => Ok(self.independent_exception::<EVENT>(mv)),
            Some(false) => Err(IllegalMove),
            None => {
                // Castling: validate final king safety without mutating caller
                // state on failure, including unusual Chess960 overlaps.
                let mut next = *self;
                let event = next.independent_exception::<EVENT>(mv);
                if next.king_attacked(side) { return Err(IllegalMove); }
                *self = next;
                Ok(event)
            }
        }
    }

    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn independent_checked_event(
        &mut self, mv: Move,
    ) -> Result<crate::move_event::MoveEvent, IllegalMove> {
        self.independent_checked::<true>(mv).map(|e| e.expect("event enabled"))
    }

    /// Checked forward transition and exact move facts, without maintaining
    /// the hash or checker caches. The input must be a logically valid Board
    /// (as for play_fast); its hash/checker caches may already be stale.
    /// On failure the board is unchanged. On success refresh_caches before
    /// reading cached hash/checkers or serializing Board96.
    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub fn play_fast_event_independent(
        &mut self, mv: Move,
    ) -> Result<crate::move_event::MoveEvent, IllegalMove> {
        self.independent_checked_event(mv)
    }

    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn checked_special_event(
        &mut self,
        mv: Move,
    ) -> Result<crate::move_event::MoveEvent, IllegalMove> {
        let event = crate::move_event::MoveEvent::from_validated(self, mv).ok_or(IllegalMove)?;
        self.play_fast(mv)?;
        Ok(event)
    }

    #[cfg(feature = "replay-foundation")]
    #[allow(dead_code)]
    #[inline(always)]
    pub(crate) fn certified_king_destination(&self, mv: Move) -> Move {
        if !mv.is_null()
            && self.occ_color(self.turn()) & bit(mv.to().0) != 0
            && self.king_square(self.turn()) == mv.from()
        {
            let kingside = mv.to().file() > mv.from().file();
            return Move::quiet(
                mv.from(),
                Square::from_coords(if kingside { 6 } else { 2 }, mv.from().rank()),
            );
        }
        mv
    }

    #[cfg(feature = "replay-foundation")]
    #[inline(always)]
    pub(crate) fn certified_special_event_reference(
        &mut self,
        mv: Move,
    ) -> crate::move_event::MoveEvent {
        let event = crate::move_event::MoveEvent::from_validated(self, mv)
            .expect("certified special event");
        self.make_move_fast(mv);
        event
    }

    /// Reverts a fast move (paired with `make_move_fast`).
    #[inline(always)]
    pub fn unmake_move_fast(&mut self, mv: Move, undo: Undo) {
        debug_assert!(
            !mv.is_null(),
            "unmake_move_fast(Move::NULL): a pass pairs with unmake_null_move"
        );
        let us = self.turn().other(); // mover
        self.set_turn(us);
        self.fullmove = undo.fullmove;
        let from = mv.from().0;
        let to = mv.to().0;

        if undo.castled {
            debug_assert_ne!(to, from, "castling move with from == to");
            let rank = from >> 3;
            let kingside = (to & 7) > (from & 7);
            let kf = (rank << 3) | if kingside { 6 } else { 2 };
            let rf = (rank << 3) | if kingside { 5 } else { 3 };
            let king_code = self.piece_code_at_color(kf, us);
            let rook_code = self.piece_code_at_color(rf, us);
            debug_assert_eq!(king_code % 6, Role::King as u8);
            debug_assert_eq!(rook_code % 6, Role::Rook as u8);
            for sq_code in [(kf, king_code), (rf, rook_code)] {
                let (sq, code) = sq_code;
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(sq);
                self.bb_remove(color, role_idx, b);
                self.occ[color] &= !b;
            }
            for sq_code in [(from, king_code), (to, rook_code)] {
                let (sq, code) = sq_code;
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(sq);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
                if role_idx == Role::King.index() {
                    self.set_king_index(color, sq);
                }
            }
            self.set_castling(undo.castling);
            self.ep = undo.ep;
            self.halfmove = undo.halfmove;
            return;
        }

        let moved = self.piece_code_at_color(to, us);
        debug_assert_ne!(moved, EMPTY, "unmake_move_fast on empty destination");
        {
            let color = (moved / 6) as usize;
            let role_idx = (moved % 6) as usize;
            let b = bit(to);
            self.bb_remove(color, role_idx, b);
            self.occ[color] &= !b;
        }
        match mv.promotion() {
            Some(_) => {
                let code = Piece::new(us, Role::Pawn).code();
                let color = (code / 6) as usize;
                let role_idx = (code % 6) as usize;
                let b = bit(from);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
            }
            None => {
                let color = (moved / 6) as usize;
                let role_idx = (moved % 6) as usize;
                let b = bit(from);
                self.bb_add(color, role_idx, b);
                self.occ[color] |= b;
                if role_idx == Role::King.index() {
                    self.set_king_index(color, from);
                }
                if moved % 6 == Role::King as u8 && (to & 7).abs_diff(from & 7) == 2 {
                    let (rfrom, rto) = match to {
                        6 => (5, 7),
                        2 => (3, 0),
                        62 => (61, 63),
                        _ => (59, 56),
                    };
                    let rook = self.piece_code_at_color(rfrom, us);
                    if rook != EMPTY {
                        let color = (rook / 6) as usize;
                        let role_idx = (rook % 6) as usize;
                        let b_from = bit(rfrom);
                        let b_to = bit(rto);
                        self.bb_remove(color, role_idx, b_from);
                        self.bb_add(color, role_idx, b_to);
                        self.occ[color] &= !b_from;
                        self.occ[color] |= b_to;
                    }
                }
            }
        }
        if undo.captured != EMPTY {
            let ep_capture = moved % 6 == Role::Pawn as u8
                && from & 7 != to & 7
                && undo.ep != crate::types::NO_EP
                && to == undo.ep;
            let cap_sq = if ep_capture {
                if us == Color::White {
                    to - 8
                } else {
                    to + 8
                }
            } else {
                to
            };
            let code = undo.captured;
            let color = (code / 6) as usize;
            let role_idx = (code % 6) as usize;
            let b = bit(cap_sq);
            self.bb_add(color, role_idx, b);
            self.occ[color] |= b;
        }
        self.set_castling(undo.castling);
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
    }

    /// Fast validation and application of `mv`: validates pseudo-legal geometry,
    /// applies via `make_move_fast`, and confirms king safety (rolling back via
    /// `unmake_move_fast` and returning [`IllegalMove`] on failure).
    ///
    /// Skips incremental Polyglot Zobrist hashing and checkers bitboard calculation.
    ///
    /// A [`Move::NULL`] passes: it is legal exactly when the side to move is not
    /// in check, and pairs with [`Board::unmake_null_move`].
    #[inline(always)]
    pub fn play_fast(&mut self, mv: Move) -> Result<Undo, IllegalMove> {
        if mv.is_null() {
            return self.make_null_move_fast();
        }
        if !self.is_pseudo_legal(mv) {
            return Err(IllegalMove);
        }
        let undo = self.make_move_fast(mv);
        let mover = self.turn().other();
        if self.attackers_to(self.king_index(mover.index()), self.turn(), self.occupied()) != 0 {
            self.unmake_move_fast(mv, undo);
            return Err(IllegalMove);
        }
        Ok(undo)
    }

    /// Validates and applies `mv`, maintaining the incremental Polyglot hash but
    /// **not** the cached `checkers` — the shape a position indexer wants: it
    /// reads `zobrist()` on every ply and never asks `in_check()`.
    ///
    /// Skips the `attackers_to` refresh [`Board::play`] pays to keep `in_check()`
    /// branch-free. `zobrist()` stays correct; `in_check()` is **stale** after the
    /// move and must not be read.
    ///
    /// A [`Move::NULL`] passes: it is legal exactly when the side to move is not
    /// in check, and pairs with [`Board::unmake_null_move`].
    #[inline(always)]
    pub fn play_hashed(&mut self, mv: Move) -> Result<Undo, IllegalMove> {
        if mv.is_null() {
            return self.make_null_move_hashed();
        }
        if !self.is_pseudo_legal(mv) {
            return Err(IllegalMove);
        }
        let undo = self.make_move_hashed(mv);
        let mover = self.turn().other();
        if self.attackers_to(self.king_index(mover.index()), self.turn(), self.occupied()) != 0 {
            self.unmake_move(mv, undo);
            return Err(IllegalMove);
        }
        Ok(undo)
    }

    /// Validates and applies `mv`, maintaining the cached `checkers` but **not**
    /// the incremental Polyglot hash — the shape a SAN writer wants: it reads
    /// `in_check()` for the check/mate suffix and never indexes a position.
    ///
    /// `in_check()` stays correct; `zobrist()` is **stale** after the move and
    /// must not be read.
    ///
    /// A [`Move::NULL`] passes: it is legal exactly when the side to move is not
    /// in check, and pairs with [`Board::unmake_null_move`].
    #[inline(always)]
    pub fn play_checkered(&mut self, mv: Move) -> Result<Undo, IllegalMove> {
        if mv.is_null() {
            return self.make_null_move_checkered();
        }
        if !self.is_pseudo_legal(mv) {
            return Err(IllegalMove);
        }
        let undo = self.make_move_checkered(mv);
        let mover = self.turn().other();
        if self.attackers_to(self.king_index(mover.index()), self.turn(), self.occupied()) != 0 {
            self.unmake_move(mv, undo);
            return Err(IllegalMove);
        }
        Ok(undo)
    }

    /// True when the move is legal in this position (without playing it).
    ///
    /// A [`Move::NULL`] is answered by its own branch, **not** by the generic body
    /// below. That body asks whether the *mover's* king survives the move — but a
    /// pass moves no king, so there is no mover's king to expose, and the only
    /// question a pass raises is whether the side to move is already in check. The
    /// generic body cannot express that: it would test the opponent's king, and
    /// return `true` on precisely the positions where a pass must be refused.
    /// The test is the same fresh `attackers_to` the pass path uses, never the
    /// cached `in_check()`.
    pub fn is_legal(&self, mv: Move) -> bool {
        if mv.is_null() {
            return self.pass_is_legal();
        }
        let code = self.piece_code_at_color(mv.from().0, self.turn());
        if !self.is_pseudo_legal_with_code(mv, code) {
            return false;
        }
        if let Some(safe) = self.king_safe_hypothetical_role(mv, code % 6) {
            return safe;
        }
        let mut tmp = *self;
        tmp.make_move_fast(mv);
        !tmp.king_attacked(self.turn())
    }

    #[inline(always)]
    fn king_safe_hypothetical_role(&self, mv: Move, role: u8) -> Option<bool> {
        let us = self.turn();
        let them = us.other();
        let f = mv.from().0;
        let t = mv.to().0;
        if self.occ[us.index()] & bit(t) != 0
            || (mv.promotion().is_some() && role != Role::Pawn as u8)
        {
            return None;
        }
        let mut captured = bit(t) & self.occ[them.index()];
        if role == Role::Pawn as u8 && f & 7 != t & 7 && captured == 0 {
            let cap = if us == Color::White {
                t.checked_sub(8)?
            } else {
                t.checked_add(8)?
            };
            if cap >= 64 {
                return None;
            }
            captured = bit(cap) & self.piece_bb(them, Role::Pawn);
        }
        let occ = (self.occupied() & !(bit(f) | captured)) | bit(t);
        let k = if role == Role::King as u8 {
            t
        } else {
            self.king_index(us.index())
        };
        // Mask the removed enemy piece at its old square, including en passant.

        return Some(!self.attacked_except(k, them, occ, captured));
    }

    pub(crate) fn definitely_no_check(&self, mv: Move) -> bool {
        let us = self.turn();
        let them = us.other();
        let f = mv.from().0;
        let t = mv.to().0;
        let Some(piece) = self.piece_at(Square(f)) else {
            return false;
        };
        if self.occ[us.index()] & bit(t) != 0
            || mv.promotion().is_some()
            || (piece.role == Role::Pawn && f & 7 != t & 7 && self.occupied() & bit(t) == 0)
        {
            return false;
        }
        let k = self.king_index(them.index());
        let source = bit(f);
        let target = bit(t);
        let (b, r) = (
            crate::bitboard::EMPTY_BISHOP_RAYS[k as usize],
            crate::bitboard::EMPTY_ROOK_RAYS[k as usize],
        );
        if source & (b | r) != 0 {
            return false;
        }
        let direct = match piece.role {
            Role::Pawn => PAWN_ATT[them.index()][k as usize],
            Role::Knight => KNIGHT_ATT[k as usize],
            Role::Bishop => b,
            Role::Rook => r,
            Role::Queen => b | r,
            Role::King => KING_ATT[k as usize],
        };
        if direct & target != 0 {
            return false;
        }
        // Legal games never start with the opponent already in check, but permissive FEN can.
        self.attackers_to(k, us, self.occupied()) == 0
    }

    /// True when `sq` is attacked by any piece of `by`.
    pub fn square_attacked(&self, sq: u8, by: Color) -> bool {
        self.attackers_to(sq, by, self.occupied()) != 0
    }

    /// Structural (pseudo-legal) validation of `mv`: piece geometry,
    /// capture/en-passant/castling preconditions. King safety is verified by
    /// `play` after applying.
    ///
    /// [`Move::NULL`] is pseudo-legal: the sentinel is structurally well-formed,
    /// needing no piece, no geometry and no capture target. Whether a pass is
    /// actually *legal* — the side to move must not be in check — belongs to
    /// [`Board::is_legal`], not to geometry.
    pub fn is_pseudo_legal(&self, mv: Move) -> bool {
        if mv.is_null() {
            return true;
        }
        self.is_pseudo_legal_with_code(mv, self.piece_code_at_color(mv.from().0, self.turn()))
    }

    #[inline(always)]
    fn is_pseudo_legal_with_code(&self, mv: Move, code: u8) -> bool {
        let from = mv.from().0;
        let to = mv.to().0;
        if from == to || from > 63 || to > 63 {
            return false;
        }
        let us = self.turn();
        let them = us.other();
        if code == EMPTY {
            return false;
        }
        let role = code % 6;
        // Only promotion codes 0..=4 are valid packed moves. A promotion
        // belongs exclusively to a pawn, including on the castling path.
        // NULL has already been handled by the checked callers.
        let promo = mv.word() >> 12;
        if promo > 4 || (promo != 0 && role != Role::Pawn as u8) {
            return false;
        }

        let df = (to & 7).abs_diff(from & 7);
        let dr = (to / 8) as i32 - (from / 8) as i32;

        // Castling is encoded king-from → rook-square (ADR-003, decision D3):
        // a king move landing on the mover's own rook. Checked before the
        // generic own-piece rejection below.
        if role == Role::King as u8 && self.occ[us.index()] & bit(to) != 0 {
            return self.is_castling_move(from, to);
        }
        if self.occ[us.index()] & bit(to) != 0 {
            return false; // cannot capture own piece
        }

        match role {
            r if r == Role::Pawn as u8 => {
                let white = us == Color::White;
                let push: i32 = if white { 8 } else { -8 };
                let to_is_promo = if white { to / 8 == 7 } else { to / 8 == 0 };
                // Promotion bit must be present exactly on the last rank.
                if mv.promotion().is_some() != to_is_promo || mv.promotion() == Some(Role::King) {
                    return false;
                }
                if df == 0 {
                    if self.occ[0] & bit(to) != 0 || self.occ[1] & bit(to) != 0 {
                        return false;
                    }
                    let sq_diff = to as i32 - from as i32;
                    if sq_diff == push {
                        true
                    } else if sq_diff == 2 * push {
                        if from / 8 != if white { 1 } else { 6 } {
                            return false;
                        }
                        let mid = ((from as i32 + to as i32) / 2) as u8;
                        if self.occ[0] & bit(mid) != 0 || self.occ[1] & bit(mid) != 0 {
                            return false;
                        }
                        true
                    } else {
                        false
                    }
                } else if df == 1 && dr == push.signum() {
                    if self.occ[them.index()] & bit(to) != 0 {
                        true
                    } else if self.occ[us.index()] & bit(to) != 0 {
                        false
                    } else {
                        if to != self.ep || to / 8 != if white { 5 } else { 2 } {
                            return false;
                        }
                        let victim = if white { to - 8 } else { to + 8 };
                        self.piece_bb(them, Role::Pawn) & bit(victim) != 0
                    }
                } else {
                    false
                }
            }
            r if r == Role::Knight as u8 => KNIGHT_ATT[from as usize] & bit(to) != 0,
            r if r == Role::Bishop as u8 => {
                attacks::bishop_attacks(from, self.occupied()) & bit(to) != 0
            }
            r if r == Role::Rook as u8 => {
                attacks::rook_attacks(from, self.occupied()) & bit(to) != 0
            }
            r if r == Role::Queen as u8 => {
                attacks::queen_attacks(from, self.occupied()) & bit(to) != 0
            }
            _ => {
                // King: one-step moves. Castling (king→own-rook words) was
                // validated above; a normal king move can never land on an
                // own rook.
                KING_ATT[from as usize] & bit(to) != 0
            }
        }
    }

    /// Bulk-counting perft: number of leaf nodes at `depth`.
    ///
    /// `depth==1` uses the `MoveCounter` bulk path (`count+=popcount` without
    /// `pop_lsb`) — the `geomean 1.23× vs cozy` win (`BENCH.md: caveat 6`,
    /// D2/2.2). This is what produces the perft lead toward ultrachess `836 Mnps`.
    ///
    /// Interior nodes use the slim `make_move_perft`/`unmake_move_perft` path
    /// which skips `zobrist`/`halfmove`/`fullmove` and `checkers` refresh
    /// (`position.rs:389` `Safe only for perft`, D3). Generation recomputes
    /// `checkers` from scratch via `attackers_to`, so the cache is not needed.
    #[inline(always)]
    fn make_perft_internal(&mut self, mv: Move) -> Undo {
        let code = self.role_at_occupied(mv.from().0, self.turn()) + self.turn() as u8 * 6;

        self.make_move_perft_known::<{ !cfg!(all()) }>(mv, code)
    }

    pub fn perft(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        if depth == 1 {
            return self.count_legal_moves() as u64;
        }

        if depth == 2 {
            let mut sink = PerftLeafSink {
                child: *self,
                nodes: 0,
            };
            self.generate_moves_into(&mut sink);
            return sink.nodes;
        }

        #[allow(unreachable_code)]
        let mut list = crate::movegen::MoveList::new();
        self.generate_moves_into(&mut list);
        let mut nodes = 0u64;

        for &mv in list.as_slice() {
            let mut child = *self;
            child.make_perft_internal(mv);
            nodes += child.perft(depth - 1);
        }

        nodes
    }

    /// Full traversal with an observable slim leaf (same state as repeated
    /// make_move_perft). No bulk counting; callback runs for every leaf.

    pub fn visit_perft_leaves<F: FnMut(&Board)>(&self, depth: u32, visitor: &mut F) -> u64 {
        if depth == 0 {
            visitor(self);
            return 1;
        }
        if depth == 1 {
            let mut sink = FullLeafSink {
                parent: self,
                visitor,
                nodes: 0,
            };
            self.generate_moves_into(&mut sink);
            return sink.nodes;
        }
        let mut list = crate::movegen::MoveList::new();
        self.generate_moves_into(&mut list);
        let mut nodes = 0;
        for &mv in list.as_slice() {
            let mut child = *self;
            child.make_perft_internal(mv);
            nodes += child.visit_perft_leaves(depth - 1, visitor);
        }
        nodes
    }

    /// Experimental depth-scoped reusable move buffers.
    ///
    /// Unlike perft, which creates one temporary MoveList per node,
    /// prepare one list per ply. Each child receives only the remaining
    /// slice, avoiding mutation of its parent's live moves.
    ///
    /// Ordinary perft remains the stable reference until both correct
    /// perft vectors and representative benchmarks are completed.
    pub fn perft_reuse(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut board = *self;
        let mut workspace: Vec<crate::movegen::MoveList> = (0..depth)
            .map(|_| crate::movegen::MoveList::new())
            .collect();

        #[inline]
        fn visit(board: &mut Board, depth: u32, lists: &mut [crate::movegen::MoveList]) -> u64 {
            if depth == 1 {
                return board.count_legal_moves() as u64;
            }
            let (moves, remaining) = lists.split_first_mut().expect("depth-scoped perft buffer");
            moves.clear();
            board.generate_moves_into(moves);
            let len = moves.len();
            let mut nodes = 0u64;
            for i in 0..len {
                let mv = moves.as_slice()[i];
                let undo = board.make_move_perft(mv);
                nodes += visit(board, depth - 1, remaining);
                board.unmake_move_perft(mv, undo);
            }
            nodes
        }
        visit(&mut board, depth, &mut workspace)
    }

    /// Visitor-pattern perft (D1): leaf `depth==1` counts via
    /// [`CountingVisitor`](crate::movegen::CountingVisitor) — `count +=
    /// popcount` **without materialising `Move` values and without
    /// `pop_lsb`** (Gigantua's visitor 2× vs movelist; MIT-clean per D5).
    /// Interior nodes still materialise moves for `make_move_perft`
    /// (unavoidable — the visitor contract deliberately carries no board
    /// mutation), so the win is concentrated at the leaves.
    pub fn perft_visitor(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        if depth == 1 {
            let mut v = crate::movegen::CountingVisitor::new();
            self.generate_visitor(&mut v);
            return v.count as u64;
        }
        let mut list = crate::movegen::MoveList::new();
        self.generate_moves_into(&mut list);
        let mut nodes = 0u64;
        let mut child = *self;
        for &mv in list.as_slice() {
            let undo = child.make_move_perft(mv);
            nodes += child.perft_visitor(depth - 1);
            child.unmake_move_perft(mv, undo);
        }
        nodes
    }

    /// Sets the FEN non-piece state and completes the placement hash. `castle_rook_sq` gives the rook square
    /// backing each right (bit 0..3 = WK, WQ, BK, BQ); rights-clearing is
    /// derived on the fly in `castle_rights_after` (close-gap D3, task 4.1 —
    /// no 64B `castle_mask` table is stored).
    pub(crate) fn set_fen_state(
        &mut self,
        turn: Color,
        castling: u8,
        castle_rook_sq: [u8; 4],
        ep: u8,
        halfmove: u16,
        fullmove: u16,
        piece_hash: u64,
    ) {
        self.set_turn(turn);
        self.set_castling(castling);
        self.set_rook_squares(castle_rook_sq);
        self.ep = ep;
        self.halfmove = halfmove;
        self.fullmove = fullmove;
        // Refresh cached checkers for the new side to move (branch-free in_check).
        self.checkers = self.attackers_to(
            self.king_index(self.turn().index()),
            self.turn().other(),
            self.occupied(),
        );
        let std_rooks: [u8; 4] = [7, 0, 63, 56];
        let mut is960 = false;
        if castling != 0 {
            for i in 0..4 {
                if castling & (1 << i) != 0 && castle_rook_sq[i] != std_rooks[i] {
                    is960 = true;
                    break;
                }
            }
            if self.king_index(Color::White.index()) != 4
                || self.king_index(Color::Black.index()) != 60
            {
                is960 = true;
            }
        }
        self.set_960(is960);
        self.hash = piece_hash ^ self.castle_rights_hash(self.rights_raw())
            ^ zobrist::ep_contribution(
                self.ep,
                self.bb(turn.index(), Role::Pawn.index()),
                PAWN_ATT[turn.other().index()][self.ep as usize & 63],
            );
        if turn == Color::White {
            self.hash ^= zobrist::turn_key();
        }
        debug_assert_eq!(self.hash, self.zobrist_full());
    }
}

struct PerftLeafSink {
    child: Board,
    nodes: u64,
}

impl PerftLeafSink {
    #[inline(always)]
    fn push_known(&mut self, mv: Move, code: u8) {
        let undo = self.child.make_move_perft_known::<false>(mv, code);
        self.nodes += self.child.count_legal_moves() as u64;
        self.child.unmake_move_perft(mv, undo);
    }
}

impl MoveSink for PerftLeafSink {
    #[inline(always)]
    fn push_one(&mut self, mv: Move) {
        let side = self.child.turn();
        let code = self.child.role_at_occupied(mv.from().0, side) + side as u8 * 6;
        self.push_known(mv, code);
    }
    #[inline(always)]
    fn push_targets(&mut self, from: u8, mut targets: u64) {
        if targets == 0 { return; }
        let side = self.child.turn();
        let code = self.child.role_at_occupied(from, side) + side as u8 * 6;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            self.push_known(Move::quiet(Square(from), Square(to)), code);
        }
    }
    #[inline(always)]
    fn push_pawn_targets_offset(&mut self, mut targets: u64, offset: i8) {
        let code = self.child.turn() as u8 * 6;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            self.push_known(Move::quiet(
                Square((to as i16 - offset as i16) as u8),
                Square(to),
            ), code);
        }
    }
    #[inline(always)]
    fn push_pawn_promotions_offset(&mut self, mut targets: u64, offset: i8) {
        let code = self.child.turn() as u8 * 6;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let base = (to as i16 - offset as i16) as u16 | ((to as u16) << 6);
            for r in 1..=4 {
                self.push_known(Move(base | (r << 12)), code);
            }
        }
    }
}

impl Board {
    #[inline(always)]
    fn ordinary_perft_child(&self, from: u8, to: u8, role: u8) -> Board {
        let us = self.turn();
        let them = us.other();
        let ui = us.index();
        let ti = them.index();
        let f = bit(from);
        let t = bit(to);
        let enemy = self.occ[ti] & t;
        if self.occ[ui] & t != 0 || (role == 0 && from & 7 != to & 7 && enemy == 0) {
            let mut c = *self;
            c.make_move_perft_known::<true>(
                Move::quiet(Square(from), Square(to)),
                role + us as u8 * 6,
            );
            return c;
        }
        let mut c = *self;
        if enemy != 0 {
            let cap = self.piece_code_at_color(to, them);
            c.bb_remove(ti, (cap % 6) as usize, t);
            c.occ[ti] &= !t;
        }

        c.bb_toggle(ui, role as usize, f ^ t);

        c.occ[ui] ^= f ^ t;
        if role == 5 {
            c.set_king_index(ui, to);
        }
        if self.rights_raw() != 0 {
            c.set_castling(self.rights_raw() & self.castle_rights_after(role, us, from, to));
        }
        c.ep = if role == 0 && from.abs_diff(to) == 16 {
            (from + to) / 2
        } else {
            NO_EP
        };
        c.set_turn(them);
        c.checkers = c.attackers_to(c.king_index(ti), us, c.occupied());
        c
    }
}

struct FullLeafSink<'a, F> {
    parent: &'a Board,
    visitor: &'a mut F,
    nodes: u64,
}

impl<F: FnMut(&Board)> MoveSink for FullLeafSink<'_, F> {
    #[inline(always)]
    fn push_one(&mut self, mv: Move) {
        let mut child = *self.parent;
        child.make_move_perft(mv);
        (self.visitor)(&child);
        self.nodes += 1;
    }
    #[inline(always)]
    fn push_targets(&mut self, from: u8, mut targets: u64) {
        if targets == 0 {
            return;
        }
        let moved = self.parent.piece_code_at_color(from, self.parent.turn());

        {
            let parent = self.parent;
            let us = parent.turn();
            let them = us.other();
            let ui = us.index();
            let ti = them.index();
            let role = moved % 6;
            let f = bit(from);
            // Only groups of nonpawns benefit from sharing source removal.
            if role != 0 {
                let mut base = *parent;
                base.bb_remove(ui, role as usize, f);
                base.occ[ui] &= !f;
                base.ep = NO_EP;
                base.set_turn(them);

                let initial = base.attackers_to(base.king_index(ti), us, base.occupied());
                while targets != 0 {
                    let to = pop_lsb(&mut targets);
                    let t = bit(to);
                    if parent.occ[ui] & t != 0 {
                        self.push_one(Move::quiet(Square(from), Square(to)));
                        continue;
                    }
                    let mut child = base;
                    if parent.occ[ti] & t != 0 {
                        let cap = parent.piece_code_at_color(to, them);
                        child.bb_remove(ti, (cap % 6) as usize, t);
                        child.occ[ti] &= !t;
                    }
                    child.bb_add(ui, role as usize, t);
                    child.occ[ui] |= t;
                    if role == 5 {
                        child.set_king_index(ui, to);
                    }
                    if parent.rights_raw() != 0 {
                        child.set_castling(
                            parent.rights_raw() & parent.castle_rights_after(role, us, from, to),
                        );
                    }

                    {
                        let king = child.king_index(ti) as usize;
                        let mut checkers = initial;
                        let mut scan = initial;
                        // Only the destination can block a previously
                        // attacking ray. Leapers have an empty between mask.
                        while scan != 0 {
                            let a = pop_lsb(&mut scan);
                            if crate::bitboard::BETWEEN[king][a as usize] & t != 0 {
                                checkers &= !bit(a);
                            }
                        }
                        let direct = match role {
                            1 => KNIGHT_ATT[king],
                            2 => crate::bitboard::EMPTY_BISHOP_RAYS[king],
                            3 => crate::bitboard::EMPTY_ROOK_RAYS[king],
                            4 => {
                                crate::bitboard::EMPTY_BISHOP_RAYS[king]
                                    | crate::bitboard::EMPTY_ROOK_RAYS[king]
                            }
                            _ => KING_ATT[king],
                        };
                        if direct & t != 0
                            && crate::bitboard::BETWEEN[king][to as usize] & child.occupied() == 0
                        {
                            checkers |= t;
                        }
                        child.checkers = checkers;
                    }

                    (self.visitor)(&child);
                    self.nodes += 1;
                }
                return;
            }
        }

        while targets != 0 {
            let to = pop_lsb(&mut targets);

            let child = self.parent.ordinary_perft_child(from, to, moved % 6);

            (self.visitor)(&child);
            self.nodes += 1;
        }
    }
    #[inline(always)]
    fn push_pawn_targets_offset(&mut self, mut targets: u64, offset: i8) {
        let moved = self.parent.turn() as u8 * 6;

        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let from = (to as i16 - offset as i16) as u8;

            let child = self.parent.ordinary_perft_child(from, to, moved % 6);

            (self.visitor)(&child);
            self.nodes += 1;
        }
    }
    #[inline(always)]
    fn push_pawn_promotions_offset(&mut self, mut targets: u64, offset: i8) {
        {
            let us = self.parent.turn();
            let ui = us.index();
            let ti = us.other().index();
            while targets != 0 {
                let to = pop_lsb(&mut targets);
                let from = (to as i16 - offset as i16) as u8;
                let mut child = *self.parent;
                let mv = Move::new(Square(from), Square(to), Some(Role::Knight));
                child.make_move_perft_known::<true>(mv, us as u8 * 6);
                (self.visitor)(&child);
                self.nodes += 1;

                for role in 2..=4 {
                    child.bb_remove(ui, role - 1, bit(to));
                    child.bb_add(ui, role, bit(to));

                    {
                        child.checkers =
                            child.attackers_to(child.king_index(ti), us, child.occupied());
                    }
                    (self.visitor)(&child);
                    self.nodes += 1;
                }
            }
        }
    }
}

// These tests exercise the independently reviewed primitives alone. They are
// not a replacement implementation of an optimized replay transition.
#[cfg(all(test, feature = "replay-foundation"))]
mod foundation_primitive_tests {
    use super::*;

    #[test]
    fn occupied_roles_match_existing_lookup() {
        let mut board = Board::startpos();
        for _ in 0..120 {
            for side in [Color::White, Color::Black] {
                let mut bits = board.occ_color(side);
                while bits != 0 {
                    let sq = bits.trailing_zeros() as u8;
                    bits &= bits - 1;
                    assert_eq!(
                        board.certified_role_at::<true>(sq, side),
                        board.certified_role_at::<false>(sq, side)
                    );
                }
            }
            let moves = board.legal_moves();
            if moves.is_empty() {
                break;
            }
            board
                .play(moves[(board.fullmove_number() as usize * 13) % moves.len()])
                .unwrap();
        }
    }

    #[test]
    fn isolated_ordinary_state_update_matches_published_quiet_move() {
        let mut a = Board::startpos();
        let mut b = a;
        let from = Square::from_alg("e2").unwrap();
        let to = Square::from_alg("e4").unwrap();
        a.update_ordinary_state(Color::White, from, to, Role::Pawn.index(), 0);
        b.make_move_fast(Move::quiet(from, to));
        a.refresh_caches().unwrap();
        b.refresh_caches().unwrap();
        assert_eq!(a.to_board96().unwrap(), b.to_board96().unwrap());
    }
}
