// SPDX-License-Identifier: MIT
use gigachess::{
    move_event::{MoveAction, MoveEvent},
    replay::{
        research::{SharedStartCertifiedBytes, ValidatedReplayStart},
        Flow,
    },
    Board, Color, Move, Role,
};
use std::{
    hint::black_box,
    io::{self, BufRead, Write},
    time::Instant,
};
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

#[inline(never)]
fn events<const PLANES: bool>(certs: &[SharedStartCertifiedBytes<'_>]) -> (u128, u64, u64) {
    let t = Instant::now();
    let mut h = 0u64;
    let mut n = 0u64;
    for (i, c) in black_box(certs).iter().enumerate() {
        h = h.rotate_left(7) ^ i as u64;
        let mut cb = |_: &Board, e: MoveEvent, _: usize| {
            full_event(&mut h, e);
            n += 1;
            Flow::Continue
        };
        let b = if PLANES {
            c.replay_fast_events_planes(&mut cb)
        } else {
            c.replay_fast_events_minimal(&mut cb)
        };
        black_box(b);
    }
    (t.elapsed().as_nanos(), h, n)
}
#[inline(never)]
fn positions<const ARM: u8, const EARLY: bool>(
    certs: &[SharedStartCertifiedBytes<'_>],
) -> (u128, u64, u64) {
    let t = Instant::now();
    let mut h = 0u64;
    let mut n = 0u64;
    for (i, c) in black_box(certs).iter().enumerate() {
        h = h.rotate_left(7) ^ i as u64;
        let mut cb = |b: &Board, p: usize| {
            h = h.rotate_left(7)
                ^ b.piece_bb(Color::White, Role::Bishop)
                ^ b.piece_bb(Color::Black, Role::Queen)
                ^ (p as u64);
            n += 1;
            if EARLY && p >= 12 {
                Flow::Break
            } else {
                Flow::Continue
            }
        };
        let b = match ARM {
            0 => c.replay_positions_reference(&mut cb),
            1 => c.replay_positions_minimal::<false, _>(&mut cb),
            2 => c.replay_positions_minimal::<true, _>(&mut cb),
            _ => unreachable!(),
        };
        black_box(b);
    }
    (t.elapsed().as_nanos(), h, n)
}
#[inline(never)]
fn admission<const ONCE: bool>(
    start: &Board,
    proof: &ValidatedReplayStart<'_>,
    games: &[&[u8]],
) -> (u128, u64, u64) {
    let t = Instant::now();
    let mut tokens = Vec::with_capacity(games.len());
    let mut n = 0u64;
    for &g in black_box(games) {
        let token = if ONCE {
            proof.certify_fast(g, false).unwrap()
        } else {
            SharedStartCertifiedBytes::certify_fast(start, g, false).unwrap()
        };
        assert!(token.is_same_borrow(start, g));
        n += (g.len() / 2) as u64;
        tokens.push(token);
    }
    black_box(&tokens);
    (t.elapsed().as_nanos(), tokens.len() as u64, n)
}
fn main() {
    let input = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut rest = input.as_slice();
    let mut games = Vec::new();
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        rest = &rest[4..];
        assert!(n > 0 && rest.len() >= 2 * n);
        games.push(&rest[..2 * n]);
        rest = &rest[2 * n..];
    }
    let start = Board::startpos();
    let proof = ValidatedReplayStart::new(&start).unwrap();
    let t = Instant::now();
    let certs: Vec<_> = games
        .iter()
        .map(|g| proof.certify_fast(g, false).unwrap())
        .collect();
    let cert_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let mut plies = 0usize;
    for (g, c) in games.iter().zip(&certs) {
        let mut expected = start;
        let mut b = c.replay_fast_events_planes(|post, e, i| {
            let m = Move::from_word(u16::from_le_bytes(
                g[(i - 1) * 2..i * 2].try_into().unwrap(),
            ));
            assert_eq!(e, MoveEvent::from_validated(&expected, m).unwrap());
            expected.play(m).unwrap();
            assert_eq!(post.to_fen(), expected.to_fen());
            plies += 1;
            Flow::Continue
        });
        b.refresh_caches().unwrap();
        assert_eq!(b.to_board96().unwrap(), expected.to_board96().unwrap());
        for mode in 0..3 {
            let mut expected = start;
            let mut seen = 0;
            let mut cb = |post: &Board, i: usize| {
                assert_eq!(i, seen);
                seen += 1;
                if i > 0 {
                    let m = Move::from_word(u16::from_le_bytes(
                        g[(i - 1) * 2..i * 2].try_into().unwrap(),
                    ));
                    expected.play(m).unwrap();
                }
                assert_eq!(post.to_fen(), expected.to_fen());
                Flow::Continue
            };
            let mut b = match mode {
                0 => c.replay_positions_reference(&mut cb),
                1 => c.replay_positions_minimal::<false, _>(&mut cb),
                _ => c.replay_positions_minimal::<true, _>(&mut cb),
            };
            assert_eq!(seen, g.len() / 2 + 1);
            b.refresh_caches().unwrap();
            assert_eq!(b.to_board96().unwrap(), expected.to_board96().unwrap());
        }
    }
    eprintln!(
        "cert_ns={cert_ns} parity_ns={} games={} plies={plies}",
        t.elapsed().as_nanos(),
        games.len()
    );
    for line in io::stdin().lock().lines() {
        let mode = line.unwrap();
        let (ns, h, n) = match mode.as_str() {
            "event-chain" => events::<false>(&certs),
            "event-planes" => events::<true>(&certs),
            "position-reference" => positions::<0, false>(&certs),
            "position-chain" => positions::<1, false>(&certs),
            "position-planes" => positions::<2, false>(&certs),
            "early-reference" => positions::<0, true>(&certs),
            "early-chain" => positions::<1, true>(&certs),
            "early-planes" => positions::<2, true>(&certs),
            "admission-repeat" => admission::<false>(&start, &proof, &games),
            "admission-once" => admission::<true>(&start, &proof, &games),
            _ => panic!("unknown mode"),
        };
        println!("{mode}\t{ns}\t{h:016x}\t{n}");
        io::stdout().flush().unwrap();
    }
}
