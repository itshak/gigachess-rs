// SPDX-License-Identifier: MIT
use gigachess::{
    fen::parse_fen,
    geometry as g,
    see::{self, ExchangeMode as Mode, MaterialValues},
    Board, Color, Move, Piece, Role, Square,
};

fn s(name: &str) -> Square {
    Square::from_alg(name).unwrap()
}
fn mv(from: &str, to: &str, promotion: Option<Role>) -> Move {
    Move::new(s(from), s(to), promotion)
}
fn board(fen: &str) -> Board {
    parse_fen(fen).unwrap()
}

// Independent coordinate stepping; does not use core bitboard attack tables.
fn oracle_attacks(from: Square, to: Square, p: Piece, occupied: u64) -> bool {
    if from == to {
        return false;
    }
    let df = to.file() as i32 - from.file() as i32;
    let dr = to.rank() as i32 - from.rank() as i32;
    let (af, ar) = (df.abs(), dr.abs());
    match p.role {
        Role::Pawn => af == 1 && dr == if p.color == Color::White { 1 } else { -1 },
        Role::Knight => af * ar == 2,
        Role::King => af.max(ar) == 1,
        role => {
            let diag = af == ar;
            let straight = df == 0 || dr == 0;
            if !(match role {
                Role::Bishop => diag,
                Role::Rook => straight,
                Role::Queen => diag || straight,
                _ => false,
            }) {
                return false;
            }
            for i in 1..af.max(ar) {
                let file = from.file() as i32 + i * df.signum();
                let rank = from.rank() as i32 + i * dr.signum();
                if occupied & (1 << (rank * 8 + file)) != 0 {
                    return false;
                }
            }
            true
        }
    }
}
fn oracle_mask(board: &Board, target: Square, color: Color) -> u64 {
    (0..64)
        .map(Square)
        .filter(|&from| {
            board.piece_at(from).is_some_and(|p| {
                p.color == color && oracle_attacks(from, target, p, board.occupied())
            })
        })
        .fold(0, |a, b| a | b.bit())
}
fn oracle_gain(board: &Board, m: Move, values: MaterialValues) -> Option<i32> {
    let p = board.piece_at(m.from())?;
    let victim = match board.piece_at(m.to()) {
        Some(v) if v.color != p.color && v.role != Role::King => v.role,
        None if p.role == Role::Pawn && m.from().file() != m.to().file() => Role::Pawn,
        _ => return None,
    };
    Some(
        values.value(victim)
            + m.promotion()
                .map_or(0, |r| values.value(r) - values.value(Role::Pawn)),
    )
}
fn oracle_reply(board: &Board, target: Square, values: MaterialValues) -> i32 {
    let mut best = 0;
    for m in board.legal_moves() {
        if m.to() != target {
            continue;
        }
        if let Some(gain) = oracle_gain(board, m, values) {
            let mut after = *board;
            after.play(m).unwrap();
            best = best.max(gain - oracle_reply(&after, target, values));
        }
    }
    best
}
fn oracle_see(board: &Board, m: Move, values: MaterialValues) -> Option<i32> {
    if !board.legal_moves().contains(&m) {
        return None;
    }
    let gain = oracle_gain(board, m, values)?;
    let mut after = *board;
    after.play(m).unwrap();
    Some(gain - oracle_reply(&after, m.to(), values))
}
#[test]
fn geometry_pins_and_discovery() {
    let b = board("4r1k1/8/8/8/5p2/8/4N3/4K3 w - - 0 1");
    assert_eq!(
        g::geometric_attackers(&b, s("f4"), Color::White),
        s("e2").bit()
    );
    assert_eq!(g::legal_capture_origins(&b, s("f4")), 0);
    assert_eq!(g::absolute_pins(&b, Color::White), (s("e2").bit(), 0));
    assert_eq!(
        g::attacker_counts(&b, s("f4"), Color::White),
        [0, 1, 0, 0, 0, 0]
    );
    assert_eq!(
        g::xray_attackers(&b, s("e1"), Color::Black, s("e2").bit()),
        s("e8").bit()
    );
    assert_eq!(
        &g::single_blocker_lines(&b, s("e1"), Color::Black)[..],
        &[g::LineRelation {
            slider: s("e8"),
            blocker: s("e2"),
            target: s("e1")
        }]
    );
    assert_eq!(g::between(s("e1"), s("e8")).count_ones(), 6);
    assert_eq!(g::line(s("e1"), s("e8")).count_ones(), 8);
    let r = board("4r1k1/8/8/8/8/4N3/8/4Q1K1 w - - 0 1");
    assert_eq!(
        g::single_blocker_lines(&r, s("e1"), Color::Black)[0].blocker,
        s("e3")
    );
    assert_eq!(g::absolute_pins(&r, Color::White), (0, 0));
    let before = board("4k3/8/8/8/8/8/4N3/4R2K w - - 0 1");
    let mut after = before;
    after.play(mv("e2", "f4", None)).unwrap();
    assert_eq!(
        g::newly_uncovered_checkers(&before, &after, Color::Black),
        s("e1").bit()
    );
    let v = MaterialValues::default();
    assert_eq!(
        see::evaluate(&b, mv("e2", "f4", None), v, Mode::Legal),
        None
    );
    assert_eq!(
        see::evaluate(&b, mv("e2", "f4", None), v, Mode::Geometric),
        Some(100)
    );
}
#[test]
fn special_captures() {
    let v = MaterialValues::default();
    let p = board("1r5k/P7/8/8/8/8/8/7K w - - 0 1");
    for role in [Role::Queen, Role::Rook, Role::Bishop, Role::Knight] {
        let m = mv("a7", "b8", Some(role));
        assert_eq!(
            see::evaluate(&p, m, v, Mode::Legal),
            Some(500 + v.value(role) - 100)
        );
    }
    assert_eq!(
        see::evaluate_square(&p, s("b8"), v, Mode::Legal),
        Some(1300)
    );
    let ep = board("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1");
    assert_eq!(
        see::evaluate(&ep, mv("g5", "f6", None), v, Mode::Legal),
        None
    );
    assert_eq!(
        see::evaluate(&ep, mv("g5", "f6", None), v, Mode::Geometric),
        Some(100)
    );
    let ep = board("k7/8/8/5pP1/8/8/8/7K w - f6 0 1");
    assert_eq!(
        see::evaluate_square(&ep, s("f6"), v, Mode::Legal),
        Some(100)
    );
    let king = board("4k3/8/8/8/8/4r3/4p3/4K3 w - - 0 1");
    assert_eq!(
        see::evaluate(&king, mv("e1", "e2", None), v, Mode::Legal),
        None
    );
    assert_eq!(
        see::evaluate(&king, mv("e1", "e2", None), v, Mode::Geometric),
        None
    );
    assert_eq!(see::evaluate(&p, Move::NULL, v, Mode::Legal), None);
    assert_eq!(
        see::evaluate(&p, mv("a7", "a8", Some(Role::Queen)), v, Mode::Legal),
        None
    );
    let p = board("7k/8/8/8/8/8/p7/1R5K b - - 0 1");
    assert_eq!(
        see::evaluate(&p, mv("a2", "b1", Some(Role::Knight)), v, Mode::Legal),
        Some(720)
    );
}
#[test]
fn independent_replay_geometry_and_exchange() {
    assert_eq!(std::mem::size_of::<Board>(), 96);
    let mut seed = 0x123456789abcdefu64;
    let mut checked = 0;
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "nbrknrbq/pppppppp/8/8/8/8/PPPPPPPP/NBRKNRBQ w KQkq - 0 1",
        "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
    ] {
        for _ in 0..4 {
            let mut b = board(fen);
            for ply in 0..36 {
                for sq in (0..64).map(Square) {
                    for color in [Color::White, Color::Black] {
                        assert_eq!(
                            g::geometric_attackers(&b, sq, color),
                            oracle_mask(&b, sq, color),
                            "{fen} {ply} {sq}"
                        );
                    }
                    if let Some(piece) = b.piece_at(sq) {
                        let expected = (0..64)
                            .map(Square)
                            .filter(|&t| oracle_attacks(sq, t, piece, b.occupied()))
                            .fold(0, |a, t| a | t.bit());
                        assert_eq!(
                            g::attacks_from(sq, piece.color, piece.role, b.occupied()),
                            expected
                        );
                    }
                }
                let moves = b.legal_moves();
                if moves.is_empty() {
                    break;
                }
                for &m in &moves {
                    let v = MaterialValues::default();
                    if oracle_gain(&b, m, v).is_some() {
                        assert_eq!(
                            see::evaluate(&b, m, v, Mode::Legal),
                            oracle_see(&b, m, v),
                            "{} {m}",
                            b.to_fen()
                        );
                        checked += 1;
                    }
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                b.play(moves[seed as usize % moves.len()]).unwrap();
            }
        }
    }
    assert!(checked > 100);
    eprintln!(
        "Compared {checked} legal initial captures with independent full-movegen exchange tree"
    );
}
