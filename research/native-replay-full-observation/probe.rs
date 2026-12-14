// SPDX-License-Identifier: MIT
//! Same whole-record checked contract in all arms; observation may stop.
use gigachess::{
    move_event::{MoveAction, MoveEvent},
    replay::{research::replay_checked_observe_full, Flow},
    Board, Color, Move, Role,
};
use std::{
    hint::black_box,
    io::{self, BufRead, Write},
    time::Instant,
};
fn reference(
    start: &Board,
    bytes: &[u8],
    mut cb: impl FnMut(&Board, MoveEvent, usize) -> Flow,
) -> (Board, usize) {
    start.to_board96().unwrap();
    assert_eq!(bytes.len() % 2, 0);
    let mut b = *start;
    let mut n = 0;
    let mut observing = true;
    for (i, w) in bytes.chunks_exact(2).enumerate() {
        let m = Move::from_word(u16::from_le_bytes([w[0], w[1]]));
        assert!(!m.is_null() && m.to() != b.king_square(b.turn().other()));
        if observing {
            let e = MoveEvent::from_validated(&b, m).unwrap();
            b.play_fast(m).unwrap();
            n = i + 1;
            observing = cb(&b, e, n) != Flow::Break;
        } else {
            b.play_fast(m).unwrap();
        }
    }
    (b, n)
}
#[inline(always)]
fn observe<const Q: u8>(b: &Board, e: MoveEvent, i: usize, h: &mut u64) -> Flow {
    // Consume board observations in both lanes. The position predicate
    // is deliberately cheap; no query-planner work or indexes.
    let white_bishop = b.piece_bb(Color::White, Role::Bishop);
    let black_queen = b.piece_bb(Color::Black, Role::Queen);
    if Q == 0 {
        // All positions, no event field demanded.
        *h = h.rotate_left(7) ^ white_bishop ^ black_queen ^ (i as u64);
    } else if Q == 1 {
        // First white bishop on b5 while black retains queen.
        if white_bishop & (1u64 << 33) != 0 && black_queen != 0 {
            *h = h.rotate_left(7) ^ i as u64;
            return Flow::Break;
        }
    } else if Q == 2 {
        // First capture of a rook; event identity is mandatory.
        if let MoveAction::Piece {
            captured: Some(c), ..
        } = e.action
        {
            if c.piece.role == Role::Rook {
                *h = h.rotate_left(7) ^ i as u64 ^ ((c.square.index() as u64) << 32);
                return Flow::Break;
            }
        }
    } else {
        // Position and event observation over a fixed early prefix.
        *h = h.rotate_left(7) ^ white_bishop ^ black_queen ^ (e.encoded.word() as u64);
        if i >= 12 {
            return Flow::Break;
        }
    }
    Flow::Continue
}
#[inline(never)]
fn sample<const ARM: u8, const Q: u8>(start: &Board, games: &[&[u8]]) -> (u128, u64, u64) {
    let t = Instant::now();
    let mut h = 0u64;
    let mut observed = 0u64;
    for (j, g) in black_box(games).iter().enumerate() {
        let mut n = 0;
        h = h.rotate_left(7) ^ j as u64;
        let mut cb = |b: &Board, e: MoveEvent, i: usize| {
            n = i;
            observe::<Q>(b, e, i, &mut h)
        };
        let b = match ARM {
            0 => reference(start, g, &mut cb).0,
            1 => {
                replay_checked_observe_full::<false, (), _, _>(
                    start,
                    g,
                    false,
                    |b, e, i| Ok(cb(b, e, i)),
                    || Ok(()),
                )
                .unwrap()
                .terminal
            }
            2 => {
                replay_checked_observe_full::<true, (), _, _>(
                    start,
                    g,
                    false,
                    |b, e, i| Ok(cb(b, e, i)),
                    || Ok(()),
                )
                .unwrap()
                .terminal
            }
            _ => unreachable!(),
        };
        black_box(b);
        observed += n as u64;
        h = h.rotate_left(7) ^ n as u64;
    }
    (t.elapsed().as_nanos(), h, observed)
}
fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut rest = data.as_slice();
    let mut games = Vec::new();
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        rest = &rest[4..];
        assert!(n > 0 && rest.len() >= 2 * n);
        games.push(&rest[..2 * n]);
        rest = &rest[2 * n..];
    }
    let start = Board::startpos();
    let t = Instant::now();
    let mut plies = 0;
    for &g in &games {
        let mut expected = start;
        for w in g.chunks_exact(2) {
            expected
                .play(Move::from_word(u16::from_le_bytes([w[0], w[1]])))
                .unwrap();
        }
        let mut r = reference(&start, g, |_, _, i| {
            if i >= 12 {
                Flow::Break
            } else {
                Flow::Continue
            }
        })
        .0;
        r.refresh_caches().unwrap();
        assert_eq!(r.to_board96().unwrap(), expected.to_board96().unwrap());
        for mode in [false, true] {
            let mut pre = start;
            let mut observed = 0;
            let mut callback = |b: &Board, e: MoveEvent, i: usize| {
                let m = Move::from_word(u16::from_le_bytes(
                    g[(i - 1) * 2..i * 2].try_into().unwrap(),
                ));
                assert_eq!(e, MoveEvent::from_validated(&pre, m).unwrap());
                pre.play(m).unwrap();
                assert_eq!(b.to_fen(), pre.to_fen());
                observed += 1;
                Ok::<_, ()>(if i >= 12 { Flow::Break } else { Flow::Continue })
            };
            let result = if mode {
                replay_checked_observe_full::<true, (), _, _>(
                    &start,
                    g,
                    false,
                    &mut callback,
                    || Ok(()),
                )
            } else {
                replay_checked_observe_full::<false, (), _, _>(
                    &start,
                    g,
                    false,
                    &mut callback,
                    || Ok(()),
                )
            }
            .unwrap();
            assert_eq!(result.validated_plies, g.len() / 2);
            assert_eq!(result.observed_plies, observed);
            assert_eq!(observed, (g.len() / 2).min(12));
            let mut b = result.terminal;
            b.refresh_caches().unwrap();
            assert_eq!(b.to_board96().unwrap(), expected.to_board96().unwrap());
        }
        plies += g.len() / 2;
    }
    eprintln!(
        "parity_ns={} games={} plies={plies}",
        t.elapsed().as_nanos(),
        games.len()
    );
    macro_rules! q {
        ($a:literal,$q:expr) => {
            match $q {
                0 => sample::<$a, 0>(&start, &games),
                1 => sample::<$a, 1>(&start, &games),
                2 => sample::<$a, 2>(&start, &games),
                3 => sample::<$a, 3>(&start, &games),
                _ => unreachable!(),
            }
        };
    }
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (a, qv) = line.split_once(':').unwrap();
        let qv = qv.parse::<u8>().unwrap();
        let (ns, h, n) = match a {
            "reference" => q!(0, qv),
            "checked-tail" => q!(1, qv),
            "minimal-tail" => q!(2, qv),
            _ => panic!("arm"),
        };
        println!("{line}\t{ns}\t{h:016x}\t{n}");
        io::stdout().flush().unwrap();
    }
}
