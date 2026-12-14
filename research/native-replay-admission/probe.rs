// SPDX-License-Identifier: MIT
//! Timed checked certification over exactly the same immutable byte ranges.
//! Replay verification and admission timing have separate timers.
use gigachess::{
    move_event::MoveEvent,
    replay::{research::CertifiedBytes, Flow},
    Board, Move,
};
use std::{
    hint::black_box,
    io::{self, BufRead, Write},
    time::Instant,
};
fn main() {
    let input = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut rest = input.as_slice();
    let mut games = Vec::new();
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        rest = &rest[4..];
        assert!(n > 0 && rest.len() >= n * 2);
        games.push(&rest[..n * 2]);
        rest = &rest[n * 2..];
    }
    let start = Board::startpos();
    let t = Instant::now();
    let mut plies = 0u64;
    for &g in &games {
        let full = CertifiedBytes::certify(&start, g, false).unwrap();
        let fast = CertifiedBytes::certify_fast(&start, g, false).unwrap();
        let mut reference = start;
        let mut actual = fast.replay_fast_events_minimal(|post, e, i| {
            let raw = &g[(i - 1) * 2..i * 2];
            let m = Move::from_word(u16::from_le_bytes([raw[0], raw[1]]));
            assert_eq!(e, MoveEvent::from_validated(&reference, m).unwrap());
            reference.play(m).unwrap();
            assert_eq!(post.to_fen(), reference.to_fen());
            plies += 1;
            Flow::Continue
        });
        actual.refresh_caches().unwrap();
        assert_eq!(
            actual.to_board96().unwrap(),
            reference.to_board96().unwrap()
        );
        assert_eq!(
            full.replay_full(|_, _| Flow::Continue)
                .to_board96()
                .unwrap(),
            actual.to_board96().unwrap()
        );
    }
    eprintln!(
        "parity_ns={} games={} plies={plies}",
        t.elapsed().as_nanos(),
        games.len()
    );
    for line in io::stdin().lock().lines() {
        let mode = line.unwrap();
        let t = Instant::now();
        let mut count = 0;
        // Same output allocation strategy and exact binding for both modes.
        let mut certs = Vec::with_capacity(games.len());
        for &g in black_box(&games) {
            let c = match mode.as_str() {
                "full" => CertifiedBytes::certify(&start, g, false).unwrap(),
                "fast" => CertifiedBytes::certify_fast(&start, g, false).unwrap(),
                _ => panic!("mode"),
            };
            assert!(c.is_same_borrow(g));
            certs.push(c);
            count += g.len() / 2;
        }
        black_box(&certs);
        let elapsed = t.elapsed().as_nanos();
        println!("{mode}\t{elapsed}\t{}\t{count}", certs.len());
        io::stdout().flush().unwrap();
    }
}
