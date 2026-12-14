// SPDX-License-Identifier: MIT
use gigachess::{fen::parse_fen, move_event::MoveEvent, Board, Move};

#[test]
fn candidate_fast_transition_preserves_state_and_undo() {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/7p/4K3 w - d6 12 40",
        "4k3/8/8/8/8/8/8/R3K2R w KQ - 12 40",
        "4k3/8/8/8/8/8/8/5KR1 w G - 12 40",
        "4k3/8/8/8/8/8/8/2RK4 w C - 12 40",
        "4k3/8/8/8/8/8/8/4K3 b - - 65535 65535",
    ] {
        let start = parse_fen(fen).unwrap();
        for m in start
            .legal_moves()
            .into_iter()
            .chain(std::iter::once(Move::NULL))
        {
            let mut reference = start;
            if reference.play(m).is_err() {
                continue;
            }
            let mut fast = start;
            let mut trusted = start;
            let undo = fast.play_fast(m).unwrap();
            trusted.make_move_fast(m);
            assert_eq!(fast.to_fen(), reference.to_fen(), "{fen} {m}");
            assert_eq!(trusted.to_fen(), reference.to_fen(), "{fen} {m}");
            assert_eq!(
                MoveEvent::legal(&start, m),
                MoveEvent::from_validated(&start, m)
            );
            if !m.is_null() {
                fast.unmake_move_fast(m, undo);
                assert_eq!(fast.to_fen(), start.to_fen());
            }
        }
        for word in [0u16, 0x5001, 0xaffe, 0x7fff] {
            let mut fast = start;
            assert!(fast.play_fast(Move::from_word(word)).is_err());
            assert_eq!(fast.to_board96().unwrap(), start.to_board96().unwrap());
        }
    }
}
