// SPDX-License-Identifier: MIT
use gigachess::{
    fen::parse_fen,
    geometry as g,
    see::{self, ExchangeMode, MaterialValues},
    Board, Color, Square,
};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, reps: usize, mut f: impl FnMut() -> u64) {
    black_box(f());
    let mut times = [0f64; 7];
    let mut checksum = 0u64;
    for time in &mut times {
        let start = Instant::now();
        for _ in 0..reps {
            checksum = checksum.wrapping_add(black_box(f()));
        }
        *time = start.elapsed().as_nanos() as f64 / reps as f64;
    }
    times.sort_by(f64::total_cmp);
    println!("{name}\t{reps}\t{:.2}\t{checksum}\t{times:?}", times[3]);
}
fn main() {
    let positions = [
        ("ordinary", "4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1", "d5"),
        (
            "complex",
            "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
            "d5",
        ),
        ("promotion", "1r5k/P7/8/8/8/8/8/7K w - - 0 1", "b8"),
        ("en-passant", "k7/8/8/5pP1/8/8/8/7K w - f6 0 1", "f6"),
    ];
    let values = MaterialValues::default();
    println!("workload\treps\tmedian_ns_per_workload\tchecksum\tsamples");
    for (name, fen, square) in positions {
        let b = parse_fen(fen).unwrap();
        let t = Square::from_alg(square).unwrap();
        let moves: Vec<_> = b
            .legal_moves()
            .into_iter()
            .filter(|m| m.to() == t)
            .collect();
        measure(&format!("see-square-{name}"), 20000, || {
            see::evaluate_square(black_box(&b), t, values, ExchangeMode::Legal).unwrap_or(0) as u64
        });
        measure(&format!("see-moves-{name}"), 20000, || {
            moves
                .iter()
                .map(|&m| {
                    see::evaluate(black_box(&b), m, values, ExchangeMode::Legal).unwrap_or(0) as u64
                })
                .fold(0, u64::wrapping_add)
        });
    }
    let mut boards = Vec::new();
    let mut captures = Vec::new();
    let mut b = Board::startpos();
    let mut seed = 0x13ab12deu64;
    for _ in 0..256 {
        boards.push(b);
        let m = b.legal_moves();
        for &mv in &m {
            if b.piece_at(mv.to()).is_some_and(|p| p.color != b.turn())
                || (b
                    .piece_at(mv.from())
                    .is_some_and(|p| p.role == gigachess::Role::Pawn)
                    && mv.from().file() != mv.to().file())
            {
                captures.push((b, mv));
            }
        }
        if m.is_empty() {
            b = Board::startpos();
            continue;
        }
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        b.play(m[seed as usize % m.len()]).unwrap();
    }
    measure("attacker-enumeration-256", 2000, || {
        boards
            .iter()
            .map(|b| {
                g::geometric_attackers(black_box(b), Square::new(27), Color::White).count_ones() as u64
            })
            .sum()
    });
    measure("pin-pairs-256", 1000, || {
        boards
            .iter()
            .map(|b| {
                let (a, c) = g::absolute_pins(black_box(b), Color::White);
                (a | c).count_ones() as u64
            })
            .sum()
    });
    measure("xray-lines-256", 1000, || {
        boards
            .iter()
            .map(|b| g::single_blocker_lines(black_box(b), Square::new(27), Color::White).len() as u64)
            .sum()
    });
    measure("see-replay-sampled-256", 100, || {
        boards
            .iter()
            .map(|b| {
                see::evaluate_square(black_box(b), Square::new(27), values, ExchangeMode::Legal)
                    .unwrap_or(0) as u64
            })
            .fold(0, u64::wrapping_add)
    });

    println!("# replay capture candidates: {}", captures.len());
    measure("see-replay-captures", 100, || {
        captures
            .iter()
            .map(|(b, m)| {
                see::evaluate(black_box(b), black_box(*m), values, ExchangeMode::Legal).unwrap_or(0)
                    as u64
            })
            .fold(0, u64::wrapping_add)
    });
    measure("see-replay-exact-ge-zero", 100, || {
        captures
            .iter()
            .map(|(b, m)| {
                see::evaluate(black_box(b), black_box(*m), values, ExchangeMode::Legal)
                    .is_some_and(|s| s >= 0) as u64
            })
            .sum()
    });
    measure("see-replay-threshold-ge-zero", 100, || {
        captures
            .iter()
            .map(|(b, m)| {
                see::evaluate_at_least(black_box(b), black_box(*m), values, ExchangeMode::Legal, 0)
                    .unwrap_or(false) as u64
            })
            .sum()
    });

    measure("move-event-validated-captures", 100, || {
        captures
            .iter()
            .map(|(b, m)| {
                let event =
                    gigachess::move_event::MoveEvent::from_validated(black_box(b), black_box(*m))
                        .unwrap();
                match event.action {
                    gigachess::move_event::MoveAction::Piece { captured, to, .. } => {
                        captured.map_or(0, |c| c.square.index() as u64 + 1) + to.index() as u64
                    }
                    _ => 0,
                }
            })
            .sum()
    });
}
