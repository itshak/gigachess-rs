//! Composable geometric chess queries. No additional Board state.
// SPDX-License-Identifier: MIT
use crate::{
    attacks,
    bitboard::{pop_lsb, BETWEEN, KING_ATT, KNIGHT_ATT, LINE, PAWN_ATT},
    movegen, Board, Color, Move, Role, Square,
};

pub const ROLES: [Role; 6] = [
    Role::Pawn,
    Role::Knight,
    Role::Bishop,
    Role::Rook,
    Role::Queen,
    Role::King,
];

/// Attacks from a hypothetical piece, including the first occupied square.
/// Pawn diagonals are attacks regardless of occupancy; pins are ignored.
#[inline]
pub fn attacks_from(square: Square, color: Color, role: Role, occupied: u64) -> u64 {
    match role {
        Role::Pawn => PAWN_ATT[color.index()][square.index()],
        Role::Knight => KNIGHT_ATT[square.index()],
        Role::King => KING_ATT[square.index()],
        Role::Bishop => attacks::bishop_attacks(square.0, occupied),
        Role::Rook => attacks::rook_attacks(square.0, occupied),
        Role::Queen => attacks::queen_attacks(square.0, occupied),
    }
}

/// Geometric attackers or defenders of target, including pinned pieces.
#[inline]
pub fn geometric_attackers(board: &Board, target: Square, color: Color) -> u64 {
    board.attackers_to(target.0, color, board.occupied())
}

/// Same piece identities as board, but with removed pieces and/or added blockers.
/// Added occupancy bits do not create new piece identities.
#[inline]
pub fn attackers_with_occupancy(board: &Board, target: Square, color: Color, occupied: u64) -> u64 {
    board.attackers_to(target.0, color, occupied) & occupied
}

/// Counts in Role discriminant order. Defenders use the defended piece's color.
pub fn attacker_counts(board: &Board, target: Square, color: Color) -> [u32; 6] {
    let all = geometric_attackers(board, target, color);
    ROLES.map(|role| (all & board.piece_bb(color, role)).count_ones())
}

pub fn defenders(board: &Board, target: Square) -> u64 {
    board
        .piece_at(target)
        .map_or(0, |p| geometric_attackers(board, target, p.color))
}

/// Origins of actual legal captures to target for the side to move.
/// Includes en passant, excludes quiet moves, friendly defenders and castling.
/// Promotion alternatives are represented by a single origin bit.
pub fn legal_capture_origins(board: &Board, target: Square) -> u64 {
    let us = board.turn();
    let victim = board.piece_at(target);
    if victim.is_some_and(|p| p.color == us || p.role == Role::King) {
        return 0;
    }
    let mut candidates = geometric_attackers(board, target, us);
    if victim.is_none() {
        candidates &= board.piece_bb(us, Role::Pawn);
    }
    let mut result = 0;
    while candidates != 0 {
        let from = Square(pop_lsb(&mut candidates));
        let promotion = if board.piece_bb(us, Role::Pawn) & from.bit() != 0
            && (target.rank() == 0 || target.rank() == 7)
        {
            Some(Role::Queen)
        } else {
            None
        };
        if board.is_legal(Move::new(from, target, promotion)) {
            result |= from.bit();
        }
    }
    result
}

#[inline]
pub fn between(a: Square, b: Square) -> u64 {
    BETWEEN[a.index()][b.index()]
}
#[inline]
pub fn line(a: Square, b: Square) -> u64 {
    LINE[a.index()][b.index()]
}

/// Absolutely pinned pieces, returned as (orthogonal, diagonal) masks.
pub fn absolute_pins(board: &Board, color: Color) -> (u64, u64) {
    let own = ROLES
        .iter()
        .fold(0, |acc, &r| acc | board.piece_bb(color, r));
    let enemy = board.occupied() & !own;
    let other = color.other();
    let queens = board.piece_bb(other, Role::Queen);
    movegen::compute_pinned_split(
        board.king_square(color).0,
        board.occupied(),
        board.piece_bb(other, Role::Bishop) | queens,
        board.piece_bb(other, Role::Rook) | queens,
        own,
        enemy,
    )
}

/// Newly visible attack squares after selected blockers disappear.
pub fn xray_from(square: Square, color: Color, role: Role, occupied: u64, removed: u64) -> u64 {
    attacks_from(square, color, role, occupied & !removed)
        & !attacks_from(square, color, role, occupied)
}

/// Enemy slider origins revealed by removing selected blockers.
pub fn xray_attackers(board: &Board, target: Square, color: Color, removed: u64) -> u64 {
    attackers_with_occupancy(board, target, color, board.occupied() & !removed)
        & !geometric_attackers(board, target, color)
}

/// A slider and exactly one intervening occupied square between it and target.
/// No value, ownership or tactical classification is imposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineRelation {
    pub slider: Square,
    pub blocker: Square,
    pub target: Square,
}

/// All single-blocker slider lines toward target. Use ownership and role of
/// blocker/target to construct relative pins, skewers or discovered attacks.
pub fn single_blocker_lines(
    board: &Board,
    target: Square,
    color: Color,
) -> arrayvec::ArrayVec<LineRelation, 8> {
    let occ = board.occupied();
    let mut sliders = xray_attackers(
        board,
        target,
        color,
        attacks::queen_attacks(target.0, occ) & occ,
    );
    // Only first blockers are removed above. Verify original between occupancy
    // explicitly; no relation is returned through two or more blockers.
    let mut out = arrayvec::ArrayVec::new();
    while sliders != 0 {
        let slider = Square(pop_lsb(&mut sliders));
        let blocks = between(target, slider) & occ;
        if blocks.count_ones() == 1 {
            out.push(LineRelation {
                slider,
                blocker: Square(blocks.trailing_zeros() as u8),
                target,
            });
        }
    }
    out
}

/// Attackers newly present on the same square with the same color/role before
/// and after a transition. Excludes relocated attackers; includes discoveries
/// caused by a move or en passant. Works independently of side to move.
pub fn newly_uncovered_attackers(
    before: &Board,
    after: &Board,
    target: Square,
    color: Color,
) -> u64 {
    let stationary = ROLES.iter().fold(0, |acc, &r| {
        acc | (before.piece_bb(color, r) & after.piece_bb(color, r))
    });
    geometric_attackers(after, target, color)
        & !geometric_attackers(before, target, color)
        & stationary
}

/// Newly uncovered checkers of the specified king in the after-position.
/// Compare against the same target square, including after a king relocation.
pub fn newly_uncovered_checkers(before: &Board, after: &Board, checked: Color) -> u64 {
    newly_uncovered_attackers(before, after, after.king_square(checked), checked.other())
}
