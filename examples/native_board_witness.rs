// SPDX-License-Identifier: MIT
// Full exact outputs outside timing; no changes to historical timed bodies.
use gigachess::{fen::parse_fen, Board};
fn emit(b: &Board) {
    let fen = b.to_fen();
    let roundtrip = parse_fen(&fen).unwrap();
    assert_eq!(roundtrip.to_fen(), fen);
    assert_eq!(roundtrip.zobrist(), b.zobrist());
    print!("{fen}|{:016x}|", b.zobrist());
    for byte in b.to_board96().unwrap() {
        print!("{byte:02x}");
    }
    print!("|");
    for mv in b.legal_moves() {
        print!("{:04x},", mv.word());
    }
    println!();
}
fn main() {
    let mut seed = 0x913ed79au32;
    for _ in 0..48 {
        let mut b = Board::startpos();
        for i in 0..80 {
            if i % 4 == 0 {
                emit(&b);
            }
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let mv = moves[seed as usize % moves.len()];
            b.make_move_unchecked(mv);
        }
    }
    for fen in [
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
        "4k3/8/8/8/8/8/8/RK1R4 w DA - 0 1",
        "4k3/8/8/8/8/8/8/4K3 b - - 65535 65535",
        "k7/8/8/5p2/8/8/8/7K w - f6 0 1",
    ] {
        emit(&parse_fen(fen).unwrap());
    }
}
