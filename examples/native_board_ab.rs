// SPDX-License-Identifier: MIT
// Identical native workload for published v0.2.0 and Board96 candidate.
use gigachess::{fen::parse_fen, Board, Move};
use std::{hint::black_box, time::Instant};
fn bench(mut work: impl FnMut() -> u64, name: &str, reps: usize) {
    black_box(work());
    let mut samples = [0u128; 7];
    let mut checksum = 0u64;
    for t in &mut samples {
        let now = Instant::now();
        for _ in 0..reps {
            checksum = checksum.wrapping_add(black_box(work()));
        }
        *t = now.elapsed().as_nanos();
    }
    samples.sort_unstable();
    println!("{name}\t{}\t{checksum}\t{:?}", samples[3], samples);
}
fn main() {
    let mut boards = Vec::new();
    let mut g = Board::startpos();
    let mut seed = 0x913ed79au32;
    let mut words = Vec::new();
    for _ in 0..48 {
        g = Board::startpos();
        let mut game = Vec::new();
        for i in 0..80 {
            if i % 4 == 0 {
                boards.push(g);
            }
            let m = g.legal_moves();
            if m.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let mv = m[(seed as usize) % m.len()];
            game.push(mv);
            g.make_move_unchecked(mv);
        }
        words.push(game);
    }
    let fens = boards.iter().map(|b| b.to_fen()).collect::<Vec<_>>();
    bench(
        || {
            boards
                .iter()
                .map(|b| black_box(b.legal_moves().len()) as u64)
                .sum()
        },
        "movegen",
        500,
    );
    bench(
        || {
            boards
                .iter()
                .map(|b| {
                    let mut c = *b;
                    let m = c.legal_moves();
                    if let Some(&mv) = m.first() {
                        let u = c.make_move_unchecked(mv);
                        black_box(c.zobrist());
                        c.unmake_move(mv, u);
                    }
                    c.zobrist()
                })
                .fold(0, |a, b| a ^ b)
        },
        "make-undo",
        300,
    );
    bench(
        || {
            words
                .iter()
                .map(|game| {
                    let mut b = Board::startpos();
                    for &mv in game {
                        b.make_move_unchecked(mv);
                    }
                    b.zobrist()
                })
                .fold(0, |a, b| a ^ b)
        },
        "trusted-replay",
        400,
    );
    bench(
        || {
            words
                .iter()
                .map(|game| {
                    let mut b = Board::startpos();
                    for &mv in game {
                        b.play(mv).unwrap();
                    }
                    b.zobrist()
                })
                .fold(0, |a, b| a ^ b)
        },
        "checked-replay",
        400,
    );
    bench(
        || {
            fens.iter()
                .map(|f| parse_fen(f).unwrap().zobrist())
                .fold(0, |a, b| a ^ b)
        },
        "parse-fen",
        100,
    );
    bench(
        || {
            boards
                .iter()
                .map(|b| black_box(b.to_fen().len()) as u64)
                .sum()
        },
        "render-fen",
        100,
    );
    bench(|| Board::startpos().perft(5), "perft", 1);
    black_box(g);
    black_box(Move::from_word(0xffff));
}
