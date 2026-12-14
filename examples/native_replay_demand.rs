// SPDX-License-Identifier: MIT
//! Feature-gated experimental same-sink observation comparison.
#[cfg(not(feature = "replay-research"))]
fn main() {}
#[cfg(feature = "replay-research")]
mod experiment {
    use gigachess::{
        move_event::{MoveAction, MoveEvent},
        replay::{research::CertifiedMoves, Flow},
        Board, Move,
    };
    use std::{
        hint::black_box,
        io::{self, BufRead, Write},
        time::Instant,
    };
    fn byte(h: &mut u64, b: u8) {
        *h = (*h ^ u64::from(b)).wrapping_mul(1099511628211);
    }
    fn number(h: &mut u64, n: u64) {
        for b in n.to_le_bytes() {
            byte(h, b);
        }
    }
    fn projected(event: MoveEvent) -> Move {
        match event.action {
            MoveAction::Piece {
                from,
                to,
                castle_rook: Some(_),
                ..
            } => Move::quiet(from, to),
            _ => event.encoded,
        }
    }
    fn token(h: &mut u64, m: Move) {
        let mut buf = [0u8; 5];
        buf[..2].copy_from_slice(&m.from().to_alg());
        buf[2..4].copy_from_slice(&m.to().to_alg());
        let n = if m.is_null() {
            buf[..4].copy_from_slice(b"0000");
            4
        } else if let Some(p) = m.promotion() {
            buf[4] = p.char_upper().to_ascii_lowercase() as u8;
            5
        } else {
            4
        };
        byte(h, b'M');
        number(h, n as u64);
        for &b in &buf[..n] {
            byte(h, b);
        }
    }
    // Deliberately consume every event field, including capture identity,
    // promotion and actual rook relocation. A separate sink from UCI.
    #[inline(always)]
    fn full_event(h: &mut u64, e: MoveEvent) {
        let mut key = u64::from(e.encoded.word()) | ((e.side as u64) << 16);
        match e.action {
            MoveAction::Null => key |= 1 << 17,
            MoveAction::Piece {
                mover,
                from,
                to,
                resulting_role,
                captured,
                castle_rook,
            } => {
                key |= (mover.code() as u64) << 18;
                key |= (from.index() as u64) << 22;
                key |= (to.index() as u64) << 28;
                key |= (resulting_role as u64) << 34;
                if let Some(c) = captured {
                    key |= 1 << 37;
                    key |= (c.piece.code() as u64) << 38;
                    key |= (c.square.index() as u64) << 42;
                }
                if let Some(r) = castle_rook {
                    // Separate mixing avoids packing beyond a u64.
                    *h = h.rotate_left(7)
                        ^ (0x1000 | (r.from.index() as u64) << 6 | r.to.index() as u64);
                }
            }
        }
        *h = h.rotate_left(7) ^ key;
    }
    #[inline(always)]
    fn observe<const FULL: bool>(h: &mut u64, e: MoveEvent) {
        if FULL {
            full_event(h, e);
        } else {
            token(h, projected(e));
        }
    }
    #[inline(never)]
    fn sample<const MODE: u8, const FULL: bool>(games: &[CertifiedMoves<'_>]) -> (u128, u64) {
        let t = Instant::now();
        let mut h = 14695981039346656037u64;
        for (i, game) in black_box(games).iter().enumerate() {
            byte(&mut h, b'G');
            number(&mut h, i as u64);
            let board = match MODE {
                0 => game.replay_fast_events_reference(|_, e, _| {
                    observe::<FULL>(&mut h, e);
                    Flow::Continue
                }),
                1 => game.replay_fast_events(|_, e, _| {
                    observe::<FULL>(&mut h, e);
                    Flow::Continue
                }),
                2 => game.replay_fast_projected(|_, m, _| {
                    token(&mut h, m);
                    Flow::Continue
                }),
                3 => game.replay_fast_events_minimal(|_, e, _| {
                    observe::<FULL>(&mut h, e);
                    Flow::Continue
                }),
                _ => unreachable!(),
            };
            black_box(board);
            byte(&mut h, b'Z');
        }
        (t.elapsed().as_nanos(), h)
    }
    pub fn run() {
        let input = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
        let mut games = Vec::new();
        let mut rest = input.as_slice();
        while !rest.is_empty() {
            let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            rest = &rest[4..];
            assert!(n > 0 && rest.len() >= n * 2);
            games.push(
                rest[..n * 2]
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]]))
                    .collect::<Vec<_>>(),
            );
            rest = &rest[n * 2..];
        }
        let start = Board::startpos();
        let t = Instant::now();
        let certified: Vec<_> = games
            .iter()
            .map(|g| CertifiedMoves::certify(&start, g, false).unwrap())
            .collect();
        eprintln!(
            "certification_ns={} games={} plies={}",
            t.elapsed().as_nanos(),
            games.len(),
            games.iter().map(Vec::len).sum::<usize>()
        );
        let t = Instant::now();
        for (g, c) in games.iter().zip(&certified) {
            let mut reference = start;
            let mut f = c.replay_fast_events(|b, e, i| {
                let m = Move::from_word(g[i - 1]);
                assert_eq!(e, MoveEvent::from_validated(&reference, m).unwrap());
                reference.play(m).unwrap();
                assert_eq!(b.to_fen(), reference.to_fen());
                Flow::Continue
            });
            f.refresh_caches().unwrap();
            assert_eq!(f.to_board96().unwrap(), reference.to_board96().unwrap());
            reference = start;
            let mut minimal = c.replay_fast_events_minimal(|b, e, i| {
                let m = Move::from_word(g[i - 1]);
                assert_eq!(e, MoveEvent::from_validated(&reference, m).unwrap());
                reference.play(m).unwrap();
                assert_eq!(b.to_fen(), reference.to_fen());
                Flow::Continue
            });
            minimal.refresh_caches().unwrap();
            assert_eq!(
                minimal.to_board96().unwrap(),
                reference.to_board96().unwrap()
            );
            reference = start;
            let mut p = c.replay_fast_projected(|b, m, i| {
                let canonical = Move::from_word(g[i - 1]);
                assert_eq!(
                    m,
                    projected(MoveEvent::from_validated(&reference, canonical).unwrap())
                );
                reference.play(canonical).unwrap();
                assert_eq!(b.to_fen(), reference.to_fen());
                Flow::Continue
            });
            p.refresh_caches().unwrap();
            assert_eq!(p.to_board96().unwrap(), reference.to_board96().unwrap());
        }
        eprintln!("parity_ns={}", t.elapsed().as_nanos());
        for line in io::stdin().lock().lines() {
            let mode = line.unwrap();
            let (ns, h) = match mode.as_str() {
                "reference" => sample::<0, false>(&certified),
                "fused" => sample::<1, false>(&certified),
                "projection" => sample::<2, false>(&certified),
                "minimal" => sample::<3, false>(&certified),
                "reference-full-event" => sample::<0, true>(&certified),
                "fused-full-event" => sample::<1, true>(&certified),
                "minimal-full-event" => sample::<3, true>(&certified),
                _ => panic!("mode"),
            };
            println!("{mode}\t{ns}\t{h:016x}");
            io::stdout().flush().unwrap();
        }
    }
}
#[cfg(feature = "replay-research")]
fn main() {
    experiment::run()
}
