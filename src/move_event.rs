//! General-purpose move facts, derived from the pre-move board.
// SPDX-License-Identifier: MIT
use crate::{Board, Color, Move, Piece, Role, Square};

/// Captured piece and its original square (off-destination for en passant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapturedPiece {
    pub square: Square,
    pub piece: Piece,
}

/// Actual rook relocation during castling, including a stationary rook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RookMove {
    pub from: Square,
    pub to: Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveAction {
    /// Analysis pass. No source, destination, captured piece or promotion.
    Null,
    Piece {
        mover: Piece,
        from: Square,
        /// Actual destination, not the encoded rook origin for castling.
        to: Square,
        /// Role on destination after the action.
        resulting_role: Role,
        captured: Option<CapturedPiece>,
        castle_rook: Option<RookMove>,
    },
}

/// Local facts for one moves2 word and its pre-move position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveEvent {
    pub side: Color,
    /// Original canonical moves2 word, including king-to-rook castling.
    pub encoded: Move,
    pub action: MoveAction,
}

// Shared capture identity for SEE and move events. The caller validates
// geometry; kings are never material victims. EP requires the correct
// target and an opposing pawn at the off-target victim square.
#[inline]
pub(crate) fn captured_piece(
    board: &Board,
    from: Square,
    to: Square,
    mover: Piece,
) -> Option<CapturedPiece> {
    captured_piece_with_destination(board, from, to, mover, board.piece_at(to))
}

#[inline]
fn captured_piece_with_destination(
    board: &Board,
    from: Square,
    to: Square,
    mover: Piece,
    destination: Option<Piece>,
) -> Option<CapturedPiece> {
    match destination {
        Some(piece) if piece.color != mover.color && piece.role != Role::King => {
            Some(CapturedPiece { square: to, piece })
        }
        None if mover.role == Role::Pawn
            && from.file() != to.file()
            && board.en_passant() == Some(to) =>
        {
            let sq = Square(if mover.color == Color::White {
                to.0.checked_sub(8)?
            } else {
                to.0.checked_add(8)?
            });
            if sq.0 >= 64 {
                return None;
            }
            let piece = board.piece_at(sq)?;
            if piece != Piece::new(mover.color.other(), Role::Pawn) {
                return None;
            }
            Some(CapturedPiece { square: sq, piece })
        }
        _ => None,
    }
}

impl MoveEvent {
    /// Describe a legal action (including legal analysis passes).
    pub fn legal(board: &Board, mv: Move) -> Option<Self> {
        if !board.is_legal(mv) {
            return None;
        }
        Self::from_validated(board, mv)
    }

    /// Describe a pseudo-legal action. Non-king-safety constraints follow
    /// Board::is_pseudo_legal; castling retains that API's path safety check.
    /// Null passes in check are structurally allowed here, not legally.
    pub fn pseudo_legal(board: &Board, mv: Move) -> Option<Self> {
        if !board.is_pseudo_legal(mv) {
            return None;
        }
        Self::from_validated(board, mv)
    }

    /// Fast local facts for an already validated canonical move on this board.
    /// No move generation, board copy, replay or king-safety recheck.
    /// Returns None for some malformed inputs, but is NOT a legality validator.
    /// For untrusted moves use legal or pseudo_legal.
    pub fn from_validated(board: &Board, mv: Move) -> Option<Self> {
        let side = board.turn();
        let event = |action| {
            Some(Self {
                side,
                encoded: mv,
                action,
            })
        };
        if mv.is_null() {
            return event(MoveAction::Null);
        }
        let from = mv.from();
        let encoded_to = mv.to();
        let mover = board.piece_at(from)?;
        if mover.color != side
            || from == encoded_to
            || mv.word() >> 12 > 4
            || (mover.role != Role::Pawn && mv.promotion().is_some())
        {
            return None;
        }
        let mut to = encoded_to;
        let mut castle_rook = None;
        let destination = board.piece_at(encoded_to);
        if let Some(p) = destination {
            if p.color == side {
                if mover.role != Role::King || p.role != Role::Rook {
                    return None;
                }
                let kingside = encoded_to.file() > from.file();
                let right = crate::types::castle_right_bit(side, kingside);
                if board.castling_rights() & (1 << right) == 0
                    || board.castling_rook_square(right) != encoded_to
                {
                    return None;
                }
                // Same FIDE destinations used by the native make/unmake path.
                to = Square::from_coords(if kingside { 6 } else { 2 }, from.rank());
                castle_rook = Some(RookMove {
                    from: encoded_to,
                    to: Square::from_coords(if kingside { 5 } else { 3 }, from.rank()),
                });
            } else if p.role == Role::King {
                return None;
            }
        }
        let captured = captured_piece_with_destination(board, from, encoded_to, mover, destination);
        if mover.role == Role::Pawn && from.file() != encoded_to.file() && captured.is_none() {
            return None;
        }
        if mover.role == Role::Pawn
            && (mv.promotion().is_some() != (to.rank() == if side == Color::White { 7 } else { 0 }))
        {
            return None;
        }
        event(MoveAction::Piece {
            mover,
            from,
            to,
            resulting_role: mv.promotion().unwrap_or(mover.role),
            captured,
            castle_rook,
        })
    }
}
