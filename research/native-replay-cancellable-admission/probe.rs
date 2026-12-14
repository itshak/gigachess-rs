// SPDX-License-Identifier: MIT
use gigachess::{replay::research::ValidatedReplayStart, Board};
use std::{
    hint::black_box,
    io::{self, BufRead, Write},
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
fn scan<const POLL: bool>(
    start: &Board,
    proof: &ValidatedReplayStart<'_>,
    games: &[&[u8]],
    flag: &AtomicBool,
) -> (u128, u64, u64) {
    let t = Instant::now();
    let mut tokens = Vec::with_capacity(games.len());
    let mut n = 0u64;
    for &g in black_box(games) {
        let token = if POLL {
            proof
                .certify_fast_with_poll(g, false, || {
                    if black_box(flag).load(Ordering::Acquire) {
                        Err("cancel")
                    } else {
                        Ok(())
                    }
                })
                .unwrap()
        } else {
            proof.certify_fast(g, false).unwrap()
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
    let flag = AtomicBool::new(false);
    for &g in &games {
        let a = proof.certify_fast(g, false).unwrap();
        let b = proof
            .certify_fast_with_poll(g, false, || Ok::<_, ()>(()))
            .unwrap();
        assert!(a.is_same_borrow(&start, g) && b.is_same_borrow(&start, g));
    }
    eprintln!(
        "games={} plies={}",
        games.len(),
        games.iter().map(|g| g.len() / 2).sum::<usize>()
    );
    for line in io::stdin().lock().lines() {
        let mode = line.unwrap();
        let (ns, h, n) = match mode.as_str() {
            "plain" => scan::<false>(&start, &proof, &games, &flag),
            "poll" => scan::<true>(&start, &proof, &games, &flag),
            _ => panic!("mode"),
        };
        println!("{mode}\t{ns}\t{h:016x}\t{n}");
        io::stdout().flush().unwrap();
    }
}
