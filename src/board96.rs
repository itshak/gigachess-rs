// SPDX-License-Identifier: MIT
//! Portable Board96 v1 codec. Private access to Board avoids FEN or an
//! intermediate mailbox. Native layout is not the wire format: pad bytes
//! and all integer encodings are defined explicitly.
use super::{Board, Color, Role, NO_EP};

pub const BOARD96_VERSION: u8 = 1;
pub const BOARD96_SIZE: usize = 96;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Board96Error {
    Length,
    Reserved,
    Turn,
    Masks,
    Kings,
    Pawns,
    Castling,
    EnPassant,
    Clocks,
    Variant,
    Checkers,
    Hash,
}
impl core::fmt::Display for Board96Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Board96 v1: {:?}", self)
    }
}
impl std::error::Error for Board96Error {}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<Board>() == 96);
    assert!(align_of::<Board>() == 32);
    assert!(offset_of!(Board, roles) == 0);
    assert!(offset_of!(Board, occ) == 48);
    assert!(offset_of!(Board, king_sq) == 64);
    assert!(offset_of!(Board, castle_rook_sq) == 66);
    assert!(offset_of!(Board, turn) == 70);
    assert!(offset_of!(Board, castling) == 71);
    assert!(offset_of!(Board, ep) == 72);
    assert!(offset_of!(Board, halfmove) == 74);
    assert!(offset_of!(Board, fullmove) == 76);
    assert!(offset_of!(Board, is_chess960) == 78);
    assert!(offset_of!(Board, hash) == 80);
    assert!(offset_of!(Board, checkers) == 88);
};

/// Uncached playable state for direct database/import boundaries. No
/// redundant occupancy, history or intermediate FEN. Color order is
/// Black, White; roles P,N,B,R,Q,K; castling rook order WK,WQ,BK,BQ.
#[derive(Clone, Copy, Debug)]
pub struct Board96Fields {
    pub roles: [u64; 6],
    pub colors: [u64; 2],
    pub kings: [u8; 2],
    pub castling_rooks: [u8; 4],
    pub turn: Color,
    pub rights: u8,
    pub ep: u8,
    pub halfmove: u16,
    pub fullmove: u16,
    pub chess960: bool,
}

impl Board {
    /// Explicitly identify the ruleset of this playable position.
    ///
    /// Active castling rights must be compatible with the requested ruleset.
    /// The inactive side's king need not occupy its original square.
    /// This validates the same invariants as Board96 v1; it does not infer
    /// historical provenance from piece placement. Hashes and moves2 are
    /// unchanged; only the existing variant bit changes.
    pub fn with_variant(mut self, variant: crate::Variant) -> Result<Self, Board96Error> {
        self.is_chess960 = variant == crate::Variant::Chess960;
        self.validate_board96(true)?;
        Ok(self)
    }

    /// Ruleset identity, independent of active castling rights.
    #[inline]
    pub fn variant(&self) -> crate::Variant {
        if self.is_chess960 {
            crate::Variant::Chess960
        } else {
            crate::Variant::Standard
        }
    }

    pub(crate) fn validate_board96(&self, caches: bool) -> Result<(), Board96Error> {
        let mut union = 0u64;
        for plane in self.roles {
            if union & plane != 0 {
                return Err(Board96Error::Masks);
            }
            union |= plane;
        }
        if self.occ[0] & self.occ[1] != 0 || union != self.occupied() {
            return Err(Board96Error::Masks);
        }
        for color in [Color::Black, Color::White] {
            let ks = self.king_sq[color.index()];
            if ks >= 64 || self.piece_bb(color, Role::King) != 1u64 << ks {
                return Err(Board96Error::Kings);
            }
        }
        let bk = self.king_sq[0];
        let wk = self.king_sq[1];
        if (bk & 7).abs_diff(wk & 7) <= 1 && (bk >> 3).abs_diff(wk >> 3) <= 1 {
            return Err(Board96Error::Kings);
        }
        if self.roles[Role::Pawn.index()] & 0xff000000000000ff != 0 {
            return Err(Board96Error::Pawns);
        }
        if self.castling & !15 != 0 {
            return Err(Board96Error::Castling);
        }
        for i in 0..4 {
            if self.castling & (1 << i) == 0 {
                continue;
            }
            let color = if i < 2 { Color::White } else { Color::Black };
            let k = self.king_sq[color.index()];
            let r = self.castle_rook_sq[i];
            let rank = if color == Color::White { 0 } else { 7 };
            if r >= 64
                || r >> 3 != rank
                || k >> 3 != rank
                || (r & 7) == (k & 7)
                || ((r & 7) > (k & 7)) != (i % 2 == 0)
                || self.piece_bb(color, Role::Rook) & (1u64 << r) == 0
                || (!self.is_chess960 && (r != [7, 0, 63, 56][i] || k != rank * 8 + 4))
            {
                return Err(Board96Error::Castling);
            }
        }
        if self.ep != NO_EP {
            let rank = if self.turn == Color::White { 5 } else { 2 };
            if self.ep >= 64 || self.ep >> 3 != rank || self.occupied() & (1u64 << self.ep) != 0 {
                return Err(Board96Error::EnPassant);
            }
            let captured = if self.turn == Color::White {
                self.ep - 8
            } else {
                self.ep + 8
            };
            if self.piece_bb(self.turn.other(), Role::Pawn) & (1u64 << captured) == 0 {
                return Err(Board96Error::EnPassant);
            }
        }
        if self.fullmove == 0 {
            return Err(Board96Error::Clocks);
        }
        // The side not to move must not remain attacked. A setup/editor
        // position is not a playable interchange payload.
        if self.king_attacked(self.turn.other()) {
            return Err(Board96Error::Kings);
        }
        if !caches {
            return Ok(());
        }
        if self.checkers
            != self.attackers_to(
                self.king_sq[self.turn.index()],
                self.turn.other(),
                self.occupied(),
            )
        {
            return Err(Board96Error::Checkers);
        }
        if self.hash != self.zobrist_full() {
            return Err(Board96Error::Hash);
        }
        Ok(())
    }

    /// Recompute both derived caches at an explicit transition from a
    /// cache-skipping replay lane to a fully cached playable board.
    /// Does not repair skipped clocks or malformed logical state.
    pub fn refresh_caches(&mut self) -> Result<(), Board96Error> {
        self.validate_board96(false)?;
        self.hash = self.zobrist_full();
        self.checkers = self.attackers_to(
            self.king_sq[self.turn.index()],
            self.turn.other(),
            self.occupied(),
        );
        Ok(())
    }

    /// Build directly from a validated logical field representation.
    /// Caches are calculated here, never accepted from an untrusted
    /// compressed storage record. Inactive rook coordinates are canonical.
    pub fn from_board96_fields(fields: Board96Fields) -> Result<Self, Board96Error> {
        let mut board = Board {
            roles: fields.roles,
            occ: fields.colors,
            king_sq: fields.kings,
            castle_rook_sq: fields.castling_rooks,
            turn: fields.turn,
            castling: fields.rights,
            ep: fields.ep,
            halfmove: fields.halfmove,
            fullmove: fields.fullmove,
            is_chess960: fields.chess960,
            hash: 0,
            checkers: 0,
        };
        for i in 0..4 {
            if board.castling & (1 << i) == 0 {
                board.castle_rook_sq[i] = 0;
            }
        }
        board.validate_board96(false)?;
        board.hash = board.zobrist_full();
        board.checkers = board.attackers_to(
            board.king_sq[board.turn.index()],
            board.turn.other(),
            board.occupied(),
        );
        Ok(board)
    }

    /// Encode a fully cached playable Board into exactly 96 portable bytes.
    /// On error the caller's destination is untouched.
    pub fn encode_board96_into(&self, out: &mut [u8]) -> Result<(), Board96Error> {
        if out.len() != BOARD96_SIZE {
            return Err(Board96Error::Length);
        }
        self.validate_board96(true)?;
        for (i, bits) in self.roles.iter().chain(self.occ.iter()).enumerate() {
            out[i * 8..i * 8 + 8].copy_from_slice(&bits.to_le_bytes());
        }
        out[64..66].copy_from_slice(&self.king_sq);
        for i in 0..4 {
            out[66 + i] = if self.castling & (1 << i) != 0 {
                self.castle_rook_sq[i]
            } else {
                0
            };
        }
        out[70] = self.turn as u8;
        out[71] = self.castling;
        out[72] = self.ep;
        out[73] = 0;
        out[74..76].copy_from_slice(&self.halfmove.to_le_bytes());
        out[76..78].copy_from_slice(&self.fullmove.to_le_bytes());
        out[78] = self.is_chess960 as u8;
        out[79] = 0;
        out[80..88].copy_from_slice(&self.hash.to_le_bytes());
        out[88..96].copy_from_slice(&self.checkers.to_le_bytes());
        Ok(())
    }

    /// Owned portable snapshot; no raw memory dump or heap allocation.
    pub fn to_board96(&self) -> Result<[u8; BOARD96_SIZE], Board96Error> {
        let mut bytes = [0u8; BOARD96_SIZE];
        self.encode_board96_into(&mut bytes)?;
        Ok(bytes)
    }

    /// Decode a Board96 v1 payload from any byte alignment. The result is
    /// published only after all invariants and both cached keys are checked.
    pub fn from_board96(bytes: &[u8]) -> Result<Self, Board96Error> {
        if bytes.len() != BOARD96_SIZE {
            return Err(Board96Error::Length);
        }
        if bytes[73] != 0 || bytes[79] != 0 {
            return Err(Board96Error::Reserved);
        }
        let turn = match bytes[70] {
            0 => Color::Black,
            1 => Color::White,
            _ => return Err(Board96Error::Turn),
        };
        let is_chess960 = match bytes[78] {
            0 => false,
            1 => true,
            _ => return Err(Board96Error::Variant),
        };
        let castle_rook_sq: [u8; 4] = bytes[66..70].try_into().unwrap();
        for (i, &r) in castle_rook_sq.iter().enumerate() {
            if bytes[71] & (1 << i) == 0 && r != 0 {
                return Err(Board96Error::Castling);
            }
        }
        let word = |i| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
        let board = Board {
            roles: core::array::from_fn(|i| word(i * 8)),
            occ: [word(48), word(56)],
            king_sq: [bytes[64], bytes[65]],
            castle_rook_sq,
            turn,
            castling: bytes[71],
            ep: bytes[72],
            halfmove: u16::from_le_bytes(bytes[74..76].try_into().unwrap()),
            fullmove: u16::from_le_bytes(bytes[76..78].try_into().unwrap()),
            is_chess960,
            hash: word(80),
            checkers: word(88),
        };
        board.validate_board96(true)?;
        Ok(board)
    }
}
