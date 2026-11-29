// SPDX-License-Identifier: MIT
use gigachess::{fen::parse_fen, Board};
use std::{hint::black_box, time::Instant};
fn main() {
    let mut b = Board::startpos();
    let mut boards = Vec::new();
    let mut seed = 0x7fc98a1fu32;
    for _ in 0..24 {
        b = Board::startpos();
        for _ in 0..80 {
            boards.push(b);
            let m = b.legal_moves();
            if m.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            b.make_move_unchecked(m[seed as usize % m.len()]);
        }
    }
    let bytes = boards
        .iter()
        .map(|b| b.to_board96().unwrap())
        .collect::<Vec<_>>();
    let fens = boards.iter().map(|b| b.to_fen()).collect::<Vec<_>>();
    for (i, b) in boards.iter().enumerate() {
        assert_eq!(
            Board::from_board96(&bytes[i])
                .unwrap()
                .to_board96()
                .unwrap(),
            bytes[i]
        );
        assert_eq!(parse_fen(&fens[i]).unwrap().zobrist(), b.zobrist());
    }
    let mut raw = [[0u128; 8]; 3];
    let mut sink = 0;
    for round in 0..8 {
        for j in 0..3 {
            let lane = if round % 2 == 0 { j } else { 2 - j };
            let t = Instant::now();
            for _ in 0..40 {
                for i in 0..boards.len() {
                    sink ^= match lane {
                        0 => black_box(parse_fen(black_box(&fens[i])).unwrap()).zobrist(),
                        1 => {
                            black_box(Board::from_board96(black_box(&bytes[i])).unwrap()).zobrist()
                        }
                        _ => {
                            let mut out = [0u8; 96];
                            boards[i].encode_board96_into(black_box(&mut out)).unwrap();
                            black_box(out[80]) as u64
                        }
                    };
                }
            }
            raw[lane][round] = t.elapsed().as_nanos();
        }
    }
    for (i, name) in ["fen-decode", "board96-decode", "board96-encode"]
        .iter()
        .enumerate()
    {
        let mut v = raw[i];
        v.sort_unstable();
        println!(
            "{name}\t{} ns/pos\t{:?}",
            v[4] as f64 / (40 * boards.len()) as f64,
            raw[i]
        );
    }
    black_box(sink);
    black_box(b);
}
