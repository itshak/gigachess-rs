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
            assert_eq!(b.zobrist(), start.zobrist(), "hash {fen} {word:04x}");
            assert_eq!(b.checkers_bb(), start.checkers_bb(), "checkers {fen} {word:04x}");
        }
    }
}

#[test]
fn checked_replay_reports_first_malformed_word() {
    let m = Move::quiet(gigachess::Square::new(12), gigachess::Square::new(28)).word();
    for bits in 5..=15 {
        let outcome = replay_moves2_stream(&[m, 0x0934 | bits << 12]);
        assert_eq!(outcome.moves_played, 1);
        assert!(!outcome.is_legal());
    }
    let invalid_knight_promotion =
        Move::quiet(gigachess::Square::new(6), gigachess::Square::new(21)).word() | 0x1000;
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

#[test]
fn js_v060_shared_replay_state_vectors() {
    for row in include_str!("data/replay-state-v1.tsv").lines() {
        if row.starts_with('#') || row.is_empty() {
            continue;
        }
        let c: Vec<_> = row.split('\t').collect();
        let mut b = parse_fen(c[1]).unwrap();
        let m = Move::from_word(u16::from_str_radix(c[3], 16).unwrap());
        assert_eq!(gigachess::san::san_to_move(&b, c[2]), Some(m), "{row}");
        assert_eq!(
            gigachess::san::move_to_san(&b, m).unwrap().as_str(),
            c[2],
            "{row}"
        );
        let start = b;
        let u = b.play(m).unwrap();
        assert_eq!(b.to_fen(), c[4], "{row}");
        assert_eq!(b.zobrist(), u64::from_str_radix(c[5], 16).unwrap(), "{row}");
        let trusted = replay_moves2_trusted(&start, &[m.word()], |_, _| Flow::Continue);
        assert_eq!(trusted, b);
        if m.is_null() {
            b.unmake_null_move(u);
        } else {
            b.unmake_move(m, u);
        }
        assert_eq!(b, start);
    }
}

#[test]
fn cache_lane_restore_matches_coherent_board() {
    let mut coherent = Board::startpos();
    let mut hashed = coherent;
    let mut checkered = coherent;
    let mut fast = coherent;
    for san in ["e4", "e5", "Bc4", "Nc6", "Qh5", "Nf6", "Qxf7#"] {
        let mv = gigachess::san::san_to_move(&coherent, san).unwrap();
        coherent.play(mv).unwrap();
        hashed.play_hashed(mv).unwrap();
        checkered.play_checkered(mv).unwrap();
        fast.play_fast(mv).unwrap();
        assert_eq!(hashed.zobrist(), coherent.zobrist());
        assert_eq!(checkered.checkers_bb(), coherent.checkers_bb());
        for mut b in [hashed, checkered, fast] {
            assert_eq!(b, coherent);
            b.refresh_caches().unwrap();
            assert_eq!(b.to_board96().unwrap(), coherent.to_board96().unwrap());
        }
    }
}

#[test]
fn move_sink_capacity_preserves_initialized_prefix() {
    use gigachess::movegen::{MoveList, MoveSink, MAX_MOVES};
    let m = Board::startpos().legal_moves()[0];
    let mut list = MoveList::new();
    for _ in 0..MAX_MOVES {
        list.push_one(m);
    }
    assert_eq!(list.len(), MAX_MOVES);
    assert!(list.as_slice().iter().all(|&word| word == m));
    let vec = list.into_arrayvec();
    assert_eq!(vec.len(), MAX_MOVES);
    assert!(vec.iter().all(|&word| word == m));
}

#[test]
#[should_panic]
fn arrayvec_sink_refuses_capacity_exhaustion() {
    use gigachess::movegen::{MoveSink, MAX_MOVES};
    let m = Board::startpos().legal_moves()[0];
    let mut list = arrayvec::ArrayVec::<Move, MAX_MOVES>::new();
    for _ in 0..MAX_MOVES {
        list.push_one(m);
    }
    list.push_one(m);
}
