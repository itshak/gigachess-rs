// SPDX-License-Identifier: MIT
//! Untimed exact outputs, independent of the aggregate timed signatures.
use gigachess::{
    fen::{parse_fen, parse_fen_with_variant},
    geometry as g,
    move_event::MoveEvent,
    see::{self, ExchangeMode, MaterialValues},
    Board, Color, Square,
};

fn emit(b: &Board) {
    let fen = b.to_fen();
    let parsed = parse_fen_with_variant(&fen, b.variant()).unwrap();
    assert_eq!(parsed.to_fen(), fen);
    assert_eq!(parsed.zobrist(), b.zobrist());
    let bytes = b.to_board96().unwrap();
    assert_eq!(parsed.to_board96().unwrap(), bytes);
    print!("board|{fen}|{:016x}|", b.zobrist());
    for byte in bytes {
        print!("{byte:02x}");
    }
    println!();
    let values = MaterialValues::default();
    for color in [Color::White, Color::Black] {
        println!("pins|{color:?}|{:?}", g::absolute_pins(b, color));
        for raw in 0..64 {
            let t = Square::new(raw);
            println!(
                "geometry|{color:?}|{raw}|{:016x}|{:?}|{:?}",
                g::geometric_attackers(b, t, color),
                g::attacker_counts(b, t, color),
                g::single_blocker_lines(b, t, color)
            );
        }
    }
    for raw in 0..64 {
        let t = Square::new(raw);
        for mode in [ExchangeMode::Legal, ExchangeMode::Geometric] {
            let exact = see::evaluate_square(b, t, values, mode);
            let threshold = see::evaluate_square_at_least(b, t, values, mode, 0);
            assert_eq!(threshold, exact.map(|v| v >= 0));
            println!(
                "square|{raw}|{mode:?}|{:?}|{:?}|{:016x}",
                exact,
                threshold,
                g::legal_capture_origins(b, t)
            );
        }
    }
    for m in b.legal_moves() {
        let event = MoveEvent::legal(b, m).unwrap();
        let exact = see::evaluate(b, m, values, ExchangeMode::Legal);
        let threshold = see::evaluate_at_least(b, m, values, ExchangeMode::Legal, 0);
        assert_eq!(threshold, exact.map(|v| v >= 0));
        let mut after = *b;
        let undo = after.make_move_unchecked(m);
        let mut checked = *b;
        checked.play(m).unwrap();
        let after_bytes = after.to_board96().unwrap();
        assert_eq!(after_bytes, checked.to_board96().unwrap());
        print!("move|{:04x}|{event:?}|{exact:?}|{threshold:?}|", m.word());
        for byte in after_bytes {
            print!("{byte:02x}");
        }
        println!();
        after.unmake_move(m, undo);
        assert_eq!(after.to_board96().unwrap(), bytes);
    }
}
fn main() {
    let mut seed = 0x913ed79au32;
    for _ in 0..12 {
        let mut b = Board::startpos();
        for i in 0..80 {
            if i % 8 == 0 {
                emit(&b);
            }
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            b.make_move_unchecked(moves[seed as usize % moves.len()]);
        }
    }
    for fen in [
        "4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1",
        "3rk3/3r4/8/3p4/2P1P3/3R4/3R4/4K3 w - - 0 1",
        "1r5k/P7/8/8/8/8/8/7K w - - 0 1",
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
        "4k3/8/8/8/8/8/8/RK1R4 w DA - 0 1",
        "4k3/8/8/8/8/8/8/4K3 b - - 65535 65535",
        "k7/8/8/5p2/8/8/8/7K w - f6 0 1",
    ] {
        emit(&parse_fen(fen).unwrap());
    }
}
