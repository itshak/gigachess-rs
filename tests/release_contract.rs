// SPDX-License-Identifier: MIT
use gigachess::{
    fen::parse_fen,
    replay::{replay_moves2_stream, replay_moves2_trusted, Flow},
    Board, Move,
};
use std::collections::HashSet;

#[test]
fn every_packed_word_is_checked_and_illegal_words_do_not_mutate() {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/8/4K3 w - d6 17 42",
        "r1k2r2/8/8/8/8/8/8/R1K2R2 w AFaf - 2 20",
    ] {
        let start = parse_fen(fen).unwrap();
        let legal: HashSet<_> = start.legal_moves().iter().map(|m| m.word()).collect();
        for word in 0..=u16::MAX {
            let m = Move::from_word(word);
            let expected = legal.contains(&word) || (m.is_null() && !start.in_check());
            assert_eq!(start.is_legal(m), expected, "{fen} {word:04x}");
            let mut b = start;
            let result = b.play(m);
            assert_eq!(result.is_ok(), expected, "{fen} {word:04x}");
            if let Ok(undo) = result {
                assert_eq!(b.zobrist(), b.zobrist_full());
                if m.is_null() {
                    b.unmake_null_move(undo)
                } else {
                    b.unmake_move(m, undo)
                }
            }
            assert_eq!(b, start, "{fen} {word:04x}");
        }
    }
}

#[test]
fn checked_replay_reports_first_malformed_word() {
    let m = Move::quiet(gigachess::Square(12), gigachess::Square(28)).word();
    for bits in 5..=15 {
        let outcome = replay_moves2_stream(&[m, 0x0934 | bits << 12]);
        assert_eq!(outcome.moves_played, 1);
        assert!(!outcome.is_legal());
    }
    let invalid_knight_promotion =
        Move::quiet(gigachess::Square(6), gigachess::Square(21)).word() | 0x1000;
    assert_eq!(
        replay_moves2_stream(&[invalid_knight_promotion]).moves_played,
        0
    );
    assert!(!replay_moves2_stream(&[invalid_knight_promotion]).is_legal());
}

#[test]
fn trusted_replay_full_state_matches_checked_at_every_ply() {
    let mut checked = Board::startpos();
    let mut words = Vec::new();
    let mut states = vec![checked];
    // Scholar's mate gives a nonzero checker cache at the final callback.
    for san in ["e4", "e5", "Bc4", "Nc6", "Qh5", "Nf6", "Qxf7#"] {
        let m = gigachess::san::san_to_move(&checked, san).unwrap();
        words.push(m.word());
        checked.play(m).unwrap();
        states.push(checked);
    }
    let start = Board::startpos();
    let result = replay_moves2_trusted(&start, &words, |b, i| {
        assert_eq!(*b, states[i]);
        assert_eq!(b.zobrist(), b.zobrist_full());
        assert_eq!(b.checkers_bb(), states[i].checkers_bb());
        Flow::Continue
    });
    assert!(result.in_check());
    assert_eq!(result, checked);
    assert_eq!(start, Board::startpos());
}
