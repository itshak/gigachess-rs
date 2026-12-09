//! Static exchange evaluation on one target square.
// SPDX-License-Identifier: MIT
use crate::{
    attacks,
    bitboard::{pop_lsb, KING_ATT, KNIGHT_ATT, PAWN_ATT},
    geometry::ROLES,
    Board, Color, Move, Piece, Role, Square,
};

/// Material units, indexed by role. King is never a capturable material item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialValues {
    pub pawn: u16,
    pub knight: u16,
    pub bishop: u16,
    pub rook: u16,
    pub queen: u16,
}
impl Default for MaterialValues {
    fn default() -> Self {
        Self {
            pawn: 100,
            knight: 320,
            bishop: 330,
            rook: 500,
            queen: 900,
        }
    }
}
impl MaterialValues {
    pub fn value(self, role: Role) -> i32 {
        i32::from(match role {
            Role::Pawn => self.pawn,
            Role::Knight => self.knight,
            Role::Bishop => self.bishop,
            Role::Rook => self.rook,
            Role::Queen => self.queen,
            Role::King => 0,
        })
    }
}

/// Legal enforces king safety for all captures. Geometric ignores non-king
/// pins and check evasion, but kings must always land on unattacked squares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeMode {
    Legal,
    Geometric,
}

#[derive(Clone, Copy)]
struct Position {
    roles: [u64; 6],
    colors: [u64; 2],
}
impl Position {
    fn from_board(board: &Board) -> Self {
        let (roles, colors) = board.exchange_planes();
        Self { roles, colors }
    }
    fn attackers(self, target: Square, color: Color) -> u64 {
        let p = self.roles;
        let occ = self.colors[0] | self.colors[1];
        let c = self.colors[color.index()];
        let k = target.index();
        (PAWN_ATT[color.other().index()][k] & p[0]
            | KNIGHT_ATT[k] & p[1]
            | KING_ATT[k] & p[5]
            | attacks::bishop_attacks(target.0, occ) & (p[2] | p[4])
            | attacks::rook_attacks(target.0, occ) & (p[3] | p[4]))
            & c
    }
    fn capture(
        mut self,
        from: Square,
        to: Square,
        captured: Square,
        piece: Piece,
        victim: Role,
        result: Role,
    ) -> Self {
        self.roles[piece.role.index()] &= !from.bit();
        self.roles[victim.index()] &= !captured.bit();
        self.colors[piece.color.index()] &= !from.bit();
        self.colors[piece.color.other().index()] &= !captured.bit();
        self.roles[result.index()] |= to.bit();
        self.colors[piece.color.index()] |= to.bit();
        self
    }
    fn safe(self, color: Color) -> bool {
        let king = self.roles[Role::King.index()] & self.colors[color.index()];
        king.count_ones() == 1
            && self.attackers(Square(king.trailing_zeros() as u8), color.other()) == 0
    }
}
const LIMIT: i32 = 4_500_000;
const PROMOTIONS: [Role; 4] = [Role::Queen, Role::Rook, Role::Bishop, Role::Knight];

// Negamax with optional stop and an immediate-gain-adjusted alpha/beta window.
// Every branch consumes a piece; recursion is finite and allocation-free.
fn reply(
    pos: Position,
    target: Square,
    side: Color,
    victim: Role,
    values: MaterialValues,
    mode: ExchangeMode,
    mut alpha: i32,
    beta: i32,
) -> i32 {
    if victim == Role::King || beta <= 0 {
        return 0;
    }
    let mut best = 0;
    alpha = alpha.max(0);
    let origins = pos.attackers(target, side);
    for role in ROLES {
        let mut candidates = origins & pos.roles[role.index()];
        while candidates != 0 {
            let from = Square(pop_lsb(&mut candidates));
            let promotions = role == Role::Pawn && (target.rank() == 0 || target.rank() == 7);
            let outcomes = if promotions {
                &PROMOTIONS[..]
            } else {
                core::slice::from_ref(&role)
            };
            for &result in outcomes {
                let gain = values.value(victim) + values.value(result) - values.value(role);
                if gain <= alpha {
                    continue;
                }
                let next =
                    pos.capture(from, target, target, Piece::new(side, role), victim, result);
                if (mode == ExchangeMode::Legal || role == Role::King) && !next.safe(side) {
                    continue;
                }
                let score = gain
                    - reply(
                        next,
                        target,
                        side.other(),
                        result,
                        values,
                        mode,
                        gain - beta,
                        gain - alpha,
                    );
                best = best.max(score);
                alpha = alpha.max(score);
                if alpha >= beta {
                    return best;
                }
            }
        }
    }
    best
}

struct InitialCapture {
    position: Position,
    side: Color,
    result: Role,
    target: Square,
    gain: i32,
}

fn prepare_capture(
    board: &Board,
    mv: Move,
    values: MaterialValues,
    mode: ExchangeMode,
) -> Option<InitialCapture> {
    prepare_capture_in(board, mv, values, mode, || Position::from_board(board))
}

#[inline]
fn prepare_capture_in(
    board: &Board,
    mv: Move,
    values: MaterialValues,
    mode: ExchangeMode,
    position: impl FnOnce() -> Position,
) -> Option<InitialCapture> {
    if mv.is_null() || !board.is_pseudo_legal(mv) {
        return None;
    }
    let side = board.turn();
    let from = mv.from();
    let to = mv.to();
    let piece = board.piece_at(from)?;
    let capture = crate::move_event::captured_piece(board, from, to, piece)?;
    let captured = capture.square;
    let victim = capture.piece.role;
    let result = mv.promotion().unwrap_or(piece.role);
    let pos = position().capture(from, to, captured, piece, victim, result);
    if (mode == ExchangeMode::Legal || piece.role == Role::King) && !pos.safe(side) {
        return None;
    }
    let gain = values.value(victim) + values.value(result) - values.value(piece.role);
    Some(InitialCapture {
        position: pos,
        side,
        result,
        target: to,
        gain,
    })
}

/// Forced first capture by side to move, followed by optimal optional
/// recaptures on its destination. Returns net material gain for the mover.
/// None means the first move is not an admissible capture (null, quiet,
/// castling, malformed or disallowed by the chosen mode).
/// Both sides may stop the exchange even in check. No other moves, positional
/// evaluation, mate or tactical consequences outside this square are modeled.
pub fn evaluate(
    board: &Board,
    mv: Move,
    values: MaterialValues,
    mode: ExchangeMode,
) -> Option<i32> {
    let c = prepare_capture(board, mv, values, mode)?;
    Some(exact_capture(c, values, mode))
}

#[inline]
fn exact_capture(c: InitialCapture, values: MaterialValues, mode: ExchangeMode) -> i32 {
    c.gain
        - reply(
            c.position,
            c.target,
            c.side.other(),
            c.result,
            values,
            mode,
            -LIMIT,
            LIMIT,
        )
}

/// Tests the same score as evaluate against a threshold using a null window.
/// None means the initial capture is inadmissible, not a failed threshold.
pub fn evaluate_at_least(
    board: &Board,
    mv: Move,
    values: MaterialValues,
    mode: ExchangeMode,
    threshold: i32,
) -> Option<bool> {
    let c = prepare_capture(board, mv, values, mode)?;
    Some(threshold_capture(c, values, mode, threshold))
}

#[inline]
fn threshold_capture(
    c: InitialCapture,
    values: MaterialValues,
    mode: ExchangeMode,
    threshold: i32,
) -> bool {
    let bound = i64::from(c.gain) - i64::from(threshold);
    if bound < 0 {
        return false;
    }
    if bound >= i64::from(LIMIT) {
        return true;
    }
    let bound = bound as i32;
    reply(
        c.position,
        c.target,
        c.side.other(),
        c.result,
        values,
        mode,
        bound,
        bound + 1,
    ) <= bound
}

// Shared initial-capture candidates for exact and threshold square evaluation.
// Returning false from the visitor stops enumeration after a proven result.
#[inline]
fn visit_square_moves(
    board: &Board,
    target: Square,
    mut visit: impl FnMut(Move) -> bool,
) -> Option<()> {
    let mut origins = crate::geometry::geometric_attackers(board, target, board.turn());
    while origins != 0 {
        let from = Square(pop_lsb(&mut origins));
        let role = board.piece_at(from)?.role;
        let outcomes = if role == Role::Pawn && (target.rank() == 0 || target.rank() == 7) {
            &PROMOTIONS[..]
        } else {
            core::slice::from_ref(&role)
        };
        for &r in outcomes {
            let promo = if r != role { Some(r) } else { None };
            if !visit(Move::new(from, target, promo)) {
                return Some(());
            }
        }
    }
    Some(())
}

/// Best forced initial capture to target by side to move, including promotion
/// choices and en passant. None if no admissible capture. May be negative.
pub fn evaluate_square(
    board: &Board,
    target: Square,
    values: MaterialValues,
    mode: ExchangeMode,
) -> Option<i32> {
    let mut best = None;
    let position = Position::from_board(board);
    visit_square_moves(board, target, |mv| {
        if let Some(capture) = prepare_capture_in(board, mv, values, mode, || position) {
            let value = exact_capture(capture, values, mode);
            best = Some(best.map_or(value, |previous: i32| previous.max(value)));
        }
        true
    })?;
    best
}

/// Tests whether the best admissible initial capture to this square meets
/// the threshold. Equivalent to evaluate_square(...).map(|v| v >= threshold).
/// None means no admissible capture, not a failed threshold. Stops on the
/// first successful capture and uses the bounded exchange search.
pub fn evaluate_square_at_least(
    board: &Board,
    target: Square,
    values: MaterialValues,
    mode: ExchangeMode,
    threshold: i32,
) -> Option<bool> {
    let mut result = None;
    let position = Position::from_board(board);
    visit_square_moves(board, target, |mv| {
        match prepare_capture_in(board, mv, values, mode, || position)
            .map(|capture| threshold_capture(capture, values, mode, threshold))
        {
            Some(true) => {
                result = Some(true);
                false
            }
            Some(false) => {
                result = Some(false);
                true
            }
            None => true,
        }
    })?;
    result
}
