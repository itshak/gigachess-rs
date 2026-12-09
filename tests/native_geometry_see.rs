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
        .map(Square::new)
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
                for sq in (0..64).map(Square::new) {
                    for color in [Color::White, Color::Black] {
                        assert_eq!(
                            g::geometric_attackers(&b, sq, color),
                            oracle_mask(&b, sq, color),
                            "{fen} {ply} {sq}"
                        );
                    }
                    if let Some(piece) = b.piece_at(sq) {
                        let expected = (0..64)
                            .map(Square::new)
                            .filter(|&t| oracle_attacks(sq, t, piece, b.occupied()))
                            .fold(0, |a, t| a | t.bit());
                        assert_eq!(
                            g::attacks_from(sq, piece.color, piece.role, b.occupied()),
                            expected
                        );
                    }
                }
                let moves = b.legal_moves();
                assert_eq!(
                    b.legal_en_passant(),
                    b.en_passant()
                        .filter(|&target| moves.iter().any(|m| m.to() == target
                            && m.from().file() != target.file()
                            && b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)))
                );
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
                        let score = see::evaluate(&b, m, v, Mode::Legal).unwrap();
                        for threshold in [
                            i32::MIN,
                            -500,
                            0,
                            100,
                            score.saturating_sub(1),
                            score,
                            score.saturating_add(1),
                            i32::MAX,
                        ] {
                            assert_eq!(
                                see::evaluate_at_least(&b, m, v, Mode::Legal, threshold),
                                Some(score >= threshold)
                            );
                        }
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

#[test]
fn shared_moves2_vectors_and_custom_values() {
    let v = MaterialValues::default();
    for row in include_str!("data/native-geometry-see-v1.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let b = board(fields[0]);
        let m = Move::from_word(fields[1].parse().unwrap());
        let expected = |i: usize| fields[i].parse::<i32>().ok();
        assert_eq!(see::evaluate(&b, m, v, Mode::Legal), expected(2), "{row}");
        assert_eq!(
            see::evaluate(&b, m, v, Mode::Geometric),
            expected(3),
            "{row}"
        );
    }
    let b = board("1r5k/P7/8/8/8/8/8/7K w - - 0 1");
    let custom = MaterialValues {
        pawn: 40,
        knight: 700,
        bishop: 20,
        rook: 60,
        queen: 50,
    };
    assert_eq!(
        see::evaluate_square(&b, s("b8"), custom, Mode::Legal),
        Some(720)
    );
    assert_eq!(
        see::evaluate(&b, mv("a7", "b8", Some(Role::Bishop)), custom, Mode::Legal),
        Some(40)
    );
}

#[test]
fn null_and_chess960_transitions() {
    let before = board("7k/8/8/8/8/8/8/2RKR3 w Q - 0 1");
    let mut after = before;
    let castle = mv("d1", "c1", None);
    assert!(before.is_legal(castle));
    assert_eq!(g::legal_capture_origins(&before, s("c1")), 0);
    after.play(castle).unwrap();
    assert_eq!(after.king_square(Color::White), s("c1"));
    assert_eq!(
        after.piece_at(s("d1")),
        Some(Piece::new(Color::White, Role::Rook))
    );
    for target in (0..64).map(Square::new) {
        for color in [Color::White, Color::Black] {
            assert_eq!(
                g::geometric_attackers(&after, target, color),
                oracle_mask(&after, target, color)
            );
        }
    }
    let mut passed = after;
    passed.make_null_move().unwrap();
    for target in (0..64).map(Square::new) {
        for color in [Color::White, Color::Black] {
            assert_eq!(
                g::geometric_attackers(&after, target, color),
                g::geometric_attackers(&passed, target, color)
            );
            assert_eq!(
                g::newly_uncovered_attackers(&after, &passed, target, color),
                0
            );
        }
    }
}

// Independent mailbox exchange tree: coordinate-stepped attacks, copied
// piece arrays, no alpha-beta and no GigaChess movegen for recaptures.
fn mailbox_attacked(pieces: &[Option<Piece>; 64], target: Square, color: Color) -> bool {
    let occ = pieces
        .iter()
        .enumerate()
        .filter(|(_, p)| p.is_some())
        .fold(0, |a, (i, _)| a | 1u64 << i);
    pieces.iter().enumerate().any(|(i, p)| {
        p.is_some_and(|p| p.color == color && oracle_attacks(Square::new(i as u8), target, p, occ))
    })
}
fn mailbox_safe(pieces: &[Option<Piece>; 64], color: Color) -> bool {
    let king = pieces
        .iter()
        .position(|&p| p == Some(Piece::new(color, Role::King)))
        .unwrap();
    !mailbox_attacked(pieces, Square::new(king as u8), color.other())
}
fn mailbox_reply(
    pieces: [Option<Piece>; 64],
    target: Square,
    side: Color,
    v: MaterialValues,
    mode: Mode,
) -> i32 {
    let victim = pieces[target.index()].unwrap();
    if victim.role == Role::King {
        return 0;
    }
    let occ = pieces
        .iter()
        .enumerate()
        .filter(|(_, p)| p.is_some())
        .fold(0, |a, (i, _)| a | 1u64 << i);
    let mut best = 0;
    for (i, p) in pieces.iter().enumerate() {
        let Some(p) = *p else {
            continue;
        };
        if p.color != side || !oracle_attacks(Square::new(i as u8), target, p, occ) {
            continue;
        }
        let promotions = [Role::Queen, Role::Rook, Role::Bishop, Role::Knight];
        let roles = if p.role == Role::Pawn && [0, 7].contains(&target.rank()) {
            &promotions[..]
        } else {
            core::slice::from_ref(&p.role)
        };
        for &role in roles {
            let mut next = pieces;
            next[i] = None;
            next[target.index()] = Some(Piece::new(side, role));
            if (mode == Mode::Legal || p.role == Role::King) && !mailbox_safe(&next, side) {
                continue;
            }
            let gain = v.value(victim.role) + v.value(role) - v.value(p.role);
            best = best.max(gain - mailbox_reply(next, target, side.other(), v, mode));
        }
    }
    best
}
#[test]
fn independent_mailbox_exchange_modes() {
    let v = MaterialValues::default();
    for fen in [
        "4r1k1/8/8/8/5p2/8/4N3/4K3 w - - 0 1",
        "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
        "4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1",
        "1r5k/P7/8/8/8/8/8/7K w - - 0 1",
        "7k/8/8/8/8/8/p7/1R5K b - - 0 1",
        "4k3/8/8/8/8/4r3/4p3/4K3 w - - 0 1",
    ] {
        let b = board(fen);
        let pieces: [Option<Piece>; 64] = std::array::from_fn(|i| b.piece_at(Square::new(i as u8)));
        for m in b.pseudo_legal_moves() {
            let Some(p) = pieces[m.from().index()] else {
                continue;
            };
            let Some(victim) = pieces[m.to().index()] else {
                continue;
            };
            if p.color == victim.color || victim.role == Role::King {
                continue;
            }
            for mode in [Mode::Legal, Mode::Geometric] {
                let result = m.promotion().unwrap_or(p.role);
                let mut next = pieces;
                next[m.from().index()] = None;
                next[m.to().index()] = Some(Piece::new(p.color, result));
                let expected = if (mode == Mode::Legal || p.role == Role::King)
                    && !mailbox_safe(&next, p.color)
                {
                    None
                } else {
                    Some(
                        v.value(victim.role) + v.value(result)
                            - v.value(p.role)
                            - mailbox_reply(next, m.to(), p.color.other(), v, mode),
                    )
                };
                assert_eq!(
                    see::evaluate(&b, m, v, mode),
                    expected,
                    "{fen} {m} {mode:?}"
                );
            }
        }
    }
}

#[test]
fn shared_geometry_vectors() {
    for row in include_str!("data/native-geometry-v1.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = row.split('\t').collect();
        let b = board(f[0]);
        let target = s(f[1]);
        let c = Color::from_char(f[2].chars().next().unwrap()).unwrap();
        let bits = |i: usize| u64::from_str_radix(f[i], 16).unwrap();
        assert_eq!(g::geometric_attackers(&b, target, c), bits(4), "{row}");
        assert_eq!(g::legal_capture_origins(&b, target), bits(5), "{row}");
        assert_eq!(g::xray_attackers(&b, target, c, bits(3)), bits(6), "{row}");
        assert_eq!(g::absolute_pins(&b, c), (bits(7), bits(8)), "{row}");
    }
}

#[test]
fn square_threshold_matches_exact_capture_selection() {
    let values = [
        MaterialValues::default(),
        MaterialValues {
            pawn: 1,
            knight: 3,
            bishop: 3,
            rook: 5,
            queen: 9,
        },
    ];
    for fen in [
        "4r1k1/8/8/8/5p2/8/4N3/4K3 w - - 0 1",
        "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
        "1r5k/P7/8/8/8/8/8/7K w - - 0 1",
        "7k/8/8/8/8/8/p7/1R5K b - - 0 1",
        "k7/8/8/r4pPK/8/8/8/8 w - f6 0 1",
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
        "4k3/8/8/8/8/4r3/4p3/4K3 w - - 0 1",
    ] {
        let b = board(fen);
        for v in values {
            for mode in [Mode::Legal, Mode::Geometric] {
                for target in (0..64).map(Square::new) {
                    let exact = see::evaluate_square(&b, target, v, mode);
                    let score = exact.unwrap_or(0);
                    for threshold in [
                        i32::MIN,
                        -100,
                        0,
                        100,
                        score.saturating_sub(1),
                        score,
                        score.saturating_add(1),
                        i32::MAX,
                    ] {
                        assert_eq!(
                            see::evaluate_square_at_least(&b, target, v, mode, threshold),
                            exact.map(|x| x >= threshold),
                            "{fen} {target:?} {mode:?} {threshold}"
                        );
                    }
                }
            }
        }
    }
}

// Independent initial square oracle. Enumerates from all mailbox squares,
// not geometric_attackers, prepare_capture, visit_square_moves or is_legal.
// Recaptures use the existing coordinate-stepped unpruned mailbox oracle.
fn oracle_square_mailbox(b: &Board, t: Square, v: MaterialValues, mode: Mode) -> Option<i32> {
    let side = b.turn();
    let pieces: [Option<Piece>; 64] = std::array::from_fn(|i| b.piece_at(Square::new(i as u8)));
    let mut best: Option<i32> = None;
    for i in 0..64 {
        let Some(p) = pieces[i] else { continue };
        let from = Square::new(i as u8);
        if p.color != side || !oracle_attacks(from, t, p, b.occupied()) {
            continue;
        }
        let captured = match pieces[t.index()] {
            Some(q) if q.color != side && q.role != Role::King => t,
            None if p.role == Role::Pawn && b.en_passant() == Some(t) => {
                let sq = Square::from_coords(t.file(), from.rank());
                if pieces[sq.index()] != Some(Piece::new(side.other(), Role::Pawn)) {
                    continue;
                }
                sq
            }
            _ => continue,
        };
        let victim = pieces[captured.index()].unwrap();
        let promotions = [Role::Queen, Role::Rook, Role::Bishop, Role::Knight];
        let results = if p.role == Role::Pawn && [0, 7].contains(&t.rank()) {
            &promotions[..]
        } else {
            core::slice::from_ref(&p.role)
        };
        for &r in results {
            let mut next = pieces;
            next[i] = None;
            next[captured.index()] = None;
            next[t.index()] = Some(Piece::new(side, r));
            if (mode == Mode::Legal || p.role == Role::King) && !mailbox_safe(&next, side) {
                continue;
            }
            let score = v.value(victim.role) + v.value(r)
                - v.value(p.role)
                - mailbox_reply(next, t, side.other(), v, mode);
            best = Some(best.map_or(score, |old| old.max(score)));
        }
    }
    best
}

#[test]
fn independent_square_see_acceptance() {
    use gigachess::{fen::parse_fen_with_variant, Variant};
    let mut boards = vec![
        board("4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1"),
        board("3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1"),
        board("4k3/8/4p3/3p4/8/8/8/3QK3 w - - 0 1"),
        board("4r1k1/8/8/8/5p2/8/4N3/4K3 w - - 0 1"),
        board("1r5k/P7/8/8/8/8/8/7K w - - 0 1"),
        board("7k/8/8/8/8/8/p7/1R5K b - - 0 1"),
        board("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1"),
        board("k7/8/8/5pP1/8/8/8/7K w - f6 0 1"),
        board("8/8/8/4k3/3Pp3/8/8/K7 b - d3 0 1"),
        board("k7/8/8/3pP3/4K3/8/8/8 w - d6 0 1"),
        board("4k3/8/8/8/8/4r3/4p3/4K3 w - - 0 1"),
    ];
    let mut seed = 0x7c32b78134123456u64;
    for (fen, variant) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            Variant::Standard,
        ),
        (
            "nbrknrbq/pppppppp/8/8/8/8/PPPPPPPP/NBRKNRBQ w KQkq - 0 1",
            Variant::Chess960,
        ),
    ] {
        let mut b = parse_fen_with_variant(fen, variant).unwrap();
        for i in 0..128 {
            if i % 2 == 0 {
                boards.push(b);
            }
            let legal = b.legal_moves();
            if legal.is_empty() {
                b = parse_fen_with_variant(fen, variant).unwrap();
                continue;
            }
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            b.play(legal[seed as usize % legal.len()]).unwrap();
        }
    }
    let values = [
        MaterialValues::default(),
        MaterialValues {
            pawn: 1,
            knight: 3,
            bishop: 3,
            rook: 5,
            queen: 9,
        },
        MaterialValues {
            pawn: 100,
            knight: 65535,
            bishop: 0,
            rook: 300,
            queen: 1,
        },
        MaterialValues {
            pawn: 65535,
            knight: 65535,
            bishop: 65535,
            rook: 65535,
            queen: 65535,
        },
        MaterialValues {
            pawn: 0,
            knight: 0,
            bishop: 0,
            rook: 0,
            queen: 0,
        },
    ];
    let mut checks = 0;
    let mut negative = 0;
    let mut absent = 0;
    let mut admissible = 0;
    for b in &boards {
        for v in values {
            for mode in [Mode::Legal, Mode::Geometric] {
                for target in (0..64).map(Square::new) {
                    let expected = oracle_square_mailbox(b, target, v, mode);
                    assert_eq!(
                        see::evaluate_square(b, target, v, mode),
                        expected,
                        "{} {target:?} {v:?} {mode:?}",
                        b.to_fen()
                    );
                    match expected {
                        None => absent += 1,
                        Some(x) => {
                            admissible += 1;
                            if x < 0 {
                                negative += 1
                            }
                        }
                    }
                    let x = expected.unwrap_or(0);
                    for threshold in [i32::MIN, -100, 0, 100, x - 1, x, x + 1, i32::MAX] {
                        assert_eq!(
                            see::evaluate_square_at_least(b, target, v, mode, threshold),
                            expected.map(|s| s >= threshold),
                            "{} {target:?} {v:?} {mode:?} {threshold}",
                            b.to_fen()
                        );
                        checks += 1;
                    }
                }
            }
        }
    }
    assert!(negative > 0 && absent > 0 && admissible > 0);
    // Nonmonotone material values make an underpromotion the best outcome.
    let b = board("1r5k/P7/8/8/8/8/8/7K w - - 0 1");
    let v = values[2];
    assert_eq!(
        see::evaluate_square(&b, s("b8"), v, Mode::Legal),
        Some(65735)
    );
    assert_eq!(
        see::evaluate_square_at_least(&b, s("b8"), v, Mode::Legal, 65735),
        Some(true)
    );
    assert_eq!(
        see::evaluate_square_at_least(&b, s("b8"), v, Mode::Legal, 65736),
        Some(false)
    );
    eprintln!("Independent square oracle: {} positions, {checks} threshold checks; {admissible} admissible, {negative} negative, {absent} absent",boards.len());
}

#[test]
fn hypothetical_occupancy_matches_coordinate_oracle() {
    // The attacker identity remains on the board, even when supplied
    // occupancy removes an attacker. The occupancy-aware geometry wrapper
    // additionally masks removed identities. Exercise both semantics.
    let mut seed = 0x5c42ba19d3e7f381u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for fen in [
        "4k3/8/8/8/8/8/8/R3K3 w Q - 0 1",
        "4k3/2b5/3r4/8/2Q5/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1",
    ] {
        let b = board(fen);
        for _ in 0..48 {
            let occupied = match next() % 4 {
                0 => b.occupied(),
                1 => next(),
                2 => b.occupied() & next(),
                _ => b.occupied() | next(),
            };
            for color in [Color::White, Color::Black] {
                for raw in 0..64 {
                    let target = Square::new(raw);
                    let expected = (0..64)
                        .map(Square::new)
                        .filter(|&from| {
                            b.piece_at(from).is_some_and(|p| {
                                p.color == color && oracle_attacks(from, target, p, occupied)
                            })
                        })
                        .fold(0, |acc, from| acc | from.bit());
                    assert_eq!(
                        b.attackers_to(raw, color, occupied),
                        expected,
                        "{fen} {target} {occupied:#x}"
                    );
                    assert_eq!(
                        g::attackers_with_occupancy(&b, target, color, occupied),
                        expected & occupied
                    );
                }
            }
        }
    }
}
