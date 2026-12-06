// SPDX-License-Identifier: MIT
// Supplemental standalone gate for the unmodified 8ff8e36c candidate.
use gigachess::{
    fen::parse_fen,
    geometry as g,
    see::{self, ExchangeMode as Mode, MaterialValues},
    Board, Color, Role, Square,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
    time::Instant,
};
struct Counting;
thread_local! { static COUNT: Cell<Option<usize>> = const { Cell::new(None) }; }
fn record() {
    let _ = COUNT.try_with(|c| {
        if let Some(n) = c.get() {
            c.set(Some(n + 1));
        }
    });
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        record();
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;
fn sq(x: &str) -> Square {
    Square::from_alg(x).unwrap()
}
fn dir(a: Square, b: Square) -> Option<(i32, i32, i32)> {
    let df = b.file() as i32 - a.file() as i32;
    let dr = b.rank() as i32 - a.rank() as i32;
    if (df == 0 && dr == 0) || (df != 0 && dr != 0 && df.abs() != dr.abs()) {
        None
    } else {
        Some((df.signum(), dr.signum(), df.abs().max(dr.abs())))
    }
}
fn step(a: Square, df: i32, dr: i32, n: i32) -> Option<Square> {
    let f = a.file() as i32 + df * n;
    let r = a.rank() as i32 + dr * n;
    if (0..8).contains(&f) && (0..8).contains(&r) {
        Some(Square::from_coords(f as u8, r as u8))
    } else {
        None
    }
}
fn walk(a: Square, b: Square) -> (u64, u64) {
    let Some((df, dr, n)) = dir(a, b) else {
        return (0, 0);
    };
    let between = (1..n)
        .filter_map(|i| step(a, df, dr, i))
        .fold(0, |a, s| a | s.bit());
    let line = (-7..=7)
        .filter_map(|i| step(a, df, dr, i))
        .fold(0, |a, s| a | s.bit());
    (between, line)
}
fn oracle_relations(b: &Board, t: Square, c: Color) -> Vec<g::LineRelation> {
    let mut out = vec![];
    for i in 0..64 {
        let from = Square(i);
        let Some(p) = b.piece_at(from) else {
            continue;
        };
        if p.color != c {
            continue;
        }
        let Some((df, dr, n)) = dir(t, from) else {
            continue;
        };
        let allowed = match p.role {
            Role::Queen => true,
            Role::Bishop => df != 0 && dr != 0,
            Role::Rook => df == 0 || dr == 0,
            _ => false,
        };
        if !allowed {
            continue;
        }
        let blockers: Vec<_> = (1..n)
            .filter_map(|j| step(t, df, dr, j))
            .filter(|&s| b.piece_at(s).is_some())
            .collect();
        if blockers.len() == 1 {
            out.push(g::LineRelation {
                slider: from,
                blocker: blockers[0],
                target: t,
            });
        }
    }
    out
}
fn exhaustive_line_and_replay_relation_oracle() {
    for a in (0..64).map(Square) {
        for b in (0..64).map(Square) {
            let (between, line) = walk(a, b);
            assert_eq!(g::between(a, b), between);
            assert_eq!(g::line(a, b), line);
        }
    }
    let mut seed = 0x9876543210abcdefu64;
    let mut positions = 0;
    let mut relation_checks = 0;
    for start in [
        Board::startpos(),
        parse_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap(),
        parse_fen("nbrknrbq/pppppppp/8/8/8/8/PPPPPPPP/NBRKNRBQ w KQkq - 0 1").unwrap(),
    ] {
        for _ in 0..8 {
            let mut b = start;
            for _ in 0..64 {
                positions += 1;
                let legal = b.legal_moves();
                for c in [Color::White, Color::Black] {
                    let king = b.king_square(c);
                    let mut hv = 0;
                    let mut dg = 0;
                    for r in oracle_relations(&b, king, c.other()) {
                        if b.piece_at(r.blocker).unwrap().color == c {
                            let (df, dr, _) = dir(king, r.slider).unwrap();
                            if df == 0 || dr == 0 {
                                hv |= r.blocker.bit();
                            } else {
                                dg |= r.blocker.bit();
                            }
                        }
                    }
                    assert_eq!(g::absolute_pins(&b, c), (hv, dg), "{}", b.to_fen());
                    for t in (0..64).map(Square) {
                        let expected = oracle_relations(&b, t, c);
                        let got = g::single_blocker_lines(&b, t, c);
                        assert_eq!(&got[..], &expected[..], "{} {t} {c:?}", b.to_fen());
                        relation_checks += 1;
                    }
                }
                for t in (0..64).map(Square) {
                    let mut expected = 0;
                    for &m in &legal {
                        if m.to() != t {
                            continue;
                        }
                        let p = b.piece_at(m.from()).unwrap();
                        if b.piece_at(t)
                            .is_some_and(|q| q.color != p.color && q.role != Role::King)
                            || (b.piece_at(t).is_none()
                                && p.role == Role::Pawn
                                && m.from().file() != t.file())
                        {
                            expected |= m.from().bit();
                        }
                    }
                    assert_eq!(
                        g::legal_capture_origins(&b, t),
                        expected,
                        "{} {t}",
                        b.to_fen()
                    );
                }
                if legal.is_empty() {
                    break;
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                b.play(legal[seed as usize % legal.len()]).unwrap();
            }
        }
    }
    println!("positions={positions} line_pairs=4096 relation_checks={relation_checks} legal_capture_queries={}",positions*64);
}
fn warmed_new_primitives_allocate_nothing() {
    let v = MaterialValues::default();
    for fen in [
        "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
        "1r5k/P7/8/8/8/8/8/7K w - - 0 1",
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
    ] {
        let b = parse_fen(fen).unwrap();
        let moves = b.legal_moves();
        for &m in &moves {
            black_box(see::evaluate(&b, m, v, Mode::Legal));
        }
        COUNT.with(|c| c.set(Some(0)));
        for _ in 0..8 {
            for t in (0..64).map(Square) {
                for c in [Color::White, Color::Black] {
                    black_box(g::geometric_attackers(&b, t, c));
                    black_box(g::attacker_counts(&b, t, c));
                    black_box(g::absolute_pins(&b, c));
                    black_box(g::single_blocker_lines(&b, t, c));
                    black_box(g::xray_attackers(&b, t, c, 0x12345678));
                    black_box(g::newly_uncovered_attackers(&b, &b, t, c));
                }
                black_box(g::legal_capture_origins(&b, t));
                black_box(see::evaluate_square(&b, t, v, Mode::Legal));
            }
            for &m in &moves {
                for mode in [Mode::Legal, Mode::Geometric] {
                    black_box(see::evaluate(&b, m, v, mode));
                    black_box(see::evaluate_at_least(&b, m, v, mode, 0));
                }
            }
        }
        assert_eq!(COUNT.with(|c| c.replace(None).unwrap()), 0);
    }
}
fn dense_exchange_probe() {
    // Dense target exchange; kings kept away from central capture square.
    let v = MaterialValues::default();
    let cases = [
        ("ordinary", "4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1", "d5"),
        (
            "stacked sliders",
            "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
            "d5",
        ),
        (
            "dense knights",
            "k7/8/2n1N3/1N3n2/3p4/1n3N2/2N1n3/7K w - - 0 1",
            "d4",
        ),
        (
            "dense sliders and knights",
            "k2r4/3R4/1bn1N1B1/1N3n2/rR1p1rR1/1n3N2/1BN1n1bK/3R4 w - - 0 1",
            "d4",
        ),
    ];
    for (name, fen, target) in cases {
        let b = parse_fen(fen).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let t = sq(target);
        for mode in [Mode::Legal, Mode::Geometric] {
            let now = Instant::now();
            let result = see::evaluate_square(&b, t, v, mode);
            let elapsed = now.elapsed();
            println!(
                "{name} {mode:?} attackers={} score={result:?} single_ns={}",
                g::geometric_attackers(&b, t, b.turn()).count_ones(),
                elapsed.as_nanos()
            );
            let moves: Vec<_> = b
                .pseudo_legal_moves()
                .into_iter()
                .filter(|m| m.to() == t)
                .collect();
            for threshold in [0, 100, 101] {
                let now = Instant::now();
                let mut any = false;
                for &m in &moves {
                    if see::evaluate_at_least(&b, m, v, mode, threshold) == Some(true) {
                        any = true;
                        break;
                    }
                }
                println!(
                    "{name} {mode:?} threshold={threshold} any={any} ns={}",
                    now.elapsed().as_nanos()
                );
                assert_eq!(any, result.is_some_and(|s| s >= threshold));
            }
            let now = Instant::now();
            for _ in 0..20 {
                assert_eq!(see::evaluate_square(black_box(&b), t, v, mode), result);
            }
            println!("{name} {mode:?} mean_ns={}", now.elapsed().as_nanos() / 20);
        }
    }
}

fn verify_event_allocations() {
    let b = Board::startpos();
    let moves = b.legal_moves();
    COUNT.with(|c| c.set(Some(0)));
    for _ in 0..128 {
        for &m in &moves {
            black_box(gigachess::move_event::MoveEvent::from_validated(&b, m));
        }
    }
    assert_eq!(COUNT.with(|c| c.replace(None).unwrap()), 0);
}

fn main() {
    verify_event_allocations();
    exhaustive_line_and_replay_relation_oracle();
    warmed_new_primitives_allocate_nothing();
    dense_exchange_probe();
    println!("all supplemental checks passed");
}
