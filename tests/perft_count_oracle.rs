// SPDX-License-Identifier: MIT
//! Independent checked full-state traversal versus private slim perft.
use gigachess::{fen::parse_fen, Board};

fn reference(board: &Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    board
        .legal_moves()
        .iter()
        .map(|&m| {
            let mut child = *board;
            child.play(m).unwrap();
            reference(&child, depth - 1)
        })
        .sum()
}
#[test]
fn counted_children_match_full_checked_positions() {
    let mut starts = vec![Board::startpos()];
    for fen in [
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "4k3/8/8/8/8/8/8/RK1R4 w DA - 0 1",
        "4k3/8/8/8/8/8/8/5KR1 w G - 0 1",
        "4k3/8/8/8/8/8/8/2RK4 w C - 0 1",
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
        "k7/8/8/r4pPK/8/8/8/8 w - f6 0 1",
        "1r5k/P7/8/8/8/8/8/7K w - - 0 1",
        "7k/8/8/8/8/8/p7/1R5K b - - 0 1",
        "4k3/8/8/8/1b6/8/4r3/4K3 w - - 0 1",
    ] {
        starts.push(parse_fen(fen).unwrap());
    }
    let mut seed = 0x319edc21u32;
    for mut b in starts {
        for i in 0..36 {
            let before = b.to_board96().unwrap();
            let depth = if i == 0 { 3 } else { 2 };
            assert_eq!(b.perft(depth), reference(&b, depth), "{}", b.to_fen());
            assert_eq!(b.to_board96().unwrap(), before);
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            b.play(moves[seed as usize % moves.len()]).unwrap();
        }
    }
}
