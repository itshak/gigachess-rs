// SPDX-License-Identifier: MIT
use gigachess::{
    fen::parse_fen,
    see::{self, ExchangeMode, MaterialValues},
    Board, Role, Square,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
    time::Instant,
};
struct Counting;
thread_local! {static COUNT:Cell<Option<usize>>=const {Cell::new(None)};}
fn tick() {
    let _ = COUNT.try_with(|c| {
        if let Some(n) = c.get() {
            c.set(Some(n + 1))
        }
    });
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        tick();
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        tick();
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        tick();
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;
fn measure(name: &str, reps: usize, mut f: impl FnMut() -> u64) -> u64 {
    let expected = black_box(f());
    COUNT.with(|c| c.set(Some(0)));
    for _ in 0..16 {
        assert_eq!(black_box(f()), expected);
    }
    let alloc = COUNT.with(|c| c.replace(None).unwrap());
    assert_eq!(alloc, 0, "{name}");
    let mut times = [0f64; 7];
    let mut check = 0u64;
    for t in &mut times {
        let start = Instant::now();
        for _ in 0..reps {
            check = check.wrapping_add(black_box(f()))
        }
        *t = start.elapsed().as_nanos() as f64 / reps as f64;
    }
    times.sort_by(f64::total_cmp);
    println!(
        "{name}\t{reps}\t{:.2}\t{check}\t{alloc}\t{times:?}",
        times[3]
    );
    expected
}
fn boolcode(v: Option<bool>) -> u64 {
    match v {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    }
}
fn main() {
    let mut positions = Vec::new();
    let mut b = Board::startpos();
    let mut seed = 0x6712523ab7123u64;
    for _ in 0..512 {
        positions.push(b);
        let moves = b.legal_moves();
        for &m in &moves {
            if b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)
                && m.from().rank().abs_diff(m.to().rank()) == 2
            {
                let mut a = b;
                a.play(m).unwrap();
                positions.push(a);
            }
        }
        if moves.is_empty() {
            b = Board::startpos();
            continue;
        }
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        b.play(moves[seed as usize % moves.len()]).unwrap();
    }
    let eps: Vec<_> = positions
        .iter()
        .filter(|b| b.en_passant().is_some())
        .copied()
        .collect();
    let fixtures = [
        ("4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1", "d5"),
        ("3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1", "d5"),
        ("4k3/8/4p3/3p4/8/8/8/3QK3 w - - 0 1", "d5"),
        ("1r5k/P7/8/8/8/8/8/7K w - - 0 1", "b8"),
        ("k7/8/8/5pP1/8/8/8/7K w - f6 0 1", "f6"),
        ("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1", "f6"),
    ];
    let mut targets: Vec<_> = fixtures
        .iter()
        .map(|(f, t)| (parse_fen(f).unwrap(), Square::from_alg(t).unwrap()))
        .collect();
    for b in positions.iter().step_by(8) {
        let mut seen = 0;
        for m in b.legal_moves() {
            if b.piece_at(m.to()).is_some_and(|p| p.color != b.turn())
                || b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)
                    && b.en_passant() == Some(m.to())
                    && m.from().file() != m.to().file()
            {
                if seen & m.to().bit() == 0 {
                    targets.push((*b, m.to()));
                    seen |= m.to().bit()
                }
            }
        }
    }
    println!(
        "# positions={} ep_targets={} capture_targets={}",
        positions.len(),
        eps.len(),
        targets.len()
    );
    let ep_fast = || {
        eps.iter()
            .map(|b| {
                black_box(b)
                    .legal_en_passant()
                    .map_or(0, |s| s.index() as u64 + 1)
            })
            .sum()
    };
    let ep_full = || {
        eps.iter()
            .map(|b| {
                let b = black_box(b);
                let t = b.en_passant().unwrap();
                if b.legal_moves().iter().any(|m| {
                    m.to() == t
                        && m.from().file() != t.file()
                        && b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)
                }) {
                    t.index() as u64 + 1
                } else {
                    0
                }
            })
            .sum()
    };
    assert_eq!(
        measure("ep-native", 500, ep_fast),
        measure("ep-movegen", 500, ep_full)
    );
    for (name, mode) in [
        ("legal", ExchangeMode::Legal),
        ("geometric", ExchangeMode::Geometric),
    ] {
        for threshold in [-100, 0, 100, 1000] {
            let v = MaterialValues::default();
            let exact = || {
                targets
                    .iter()
                    .map(|(b, t)| {
                        boolcode(
                            see::evaluate_square(black_box(b), *t, v, mode).map(|s| s >= threshold),
                        )
                    })
                    .sum()
            };
            let fast = || {
                targets
                    .iter()
                    .map(|(b, t)| {
                        boolcode(see::evaluate_square_at_least(
                            black_box(b),
                            *t,
                            v,
                            mode,
                            threshold,
                        ))
                    })
                    .sum()
            };
            assert_eq!(
                measure(&format!("square-exact-{name}-{threshold}"), 100, exact),
                measure(&format!("square-threshold-{name}-{threshold}"), 100, fast)
            );
        }
    }
}
