use gigachess::{
    database::{moves2_to_san_movetext, parse_movetext_to_moves2},
    fen::{parse_fen, parse_fen_with_variant},
    san, Board, Move, Square, Variant,
};

#[test]
fn incomplete_word_is_an_error() {
    assert!(moves2_to_san_movetext(&Board::startpos().to_fen(), &[0], "*").is_err());
}
#[test]
fn castle_spellings_agree_at_both_entry_points() {
    let fen = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
    let board = parse_fen(fen).unwrap();
    assert_eq!(
        san::san_to_move(&board, "0-0"),
        san::san_to_move(&board, "O-O")
    );
    assert_eq!(
        parse_movetext_to_moves2(fen, "0-0"),
        parse_movetext_to_moves2(fen, "O-O")
    );
}
#[test]
fn attached_pgn_annotations_are_token_boundaries() {
    let fen = Board::startpos().to_fen();
    let expected = parse_movetext_to_moves2(&fen, "e4 e5").unwrap();
    for input in ["1.e4{book} e5", "e4$1 e5", "e4 (d4 ; ) ignored\n d5) e5"] {
        assert_eq!(
            parse_movetext_to_moves2(&fen, input),
            Ok(expected.clone()),
            "{input}"
        );
    }
}
#[test]
fn checked_play_needs_an_ep_victim() {
    let fen = "k7/8/8/6P1/8/8/8/7K w - f6 0 1";
    assert!(parse_fen_with_variant(fen, Variant::Standard).is_err());
    if let Ok(mut b) = parse_fen(fen) {
        let m = Move::quiet(
            Square::from_alg("g5").unwrap(),
            Square::from_alg("f6").unwrap(),
        );
        assert!(b.play(m).is_err());
    }
}
#[test]
fn initialized_prefix_survives_bulk_overflow() {
    use gigachess::movegen::{MoveList, MoveSink};
    let mut list = MoveList::new();
    list.push_pawn_promotions_offset(u64::MAX, 0);
    let before = list.as_slice().to_vec();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| list.push_targets(0, 7))).is_err()
    );
    assert_eq!(list.into_arrayvec().as_slice(), before);
}

#[test]
fn ep_metadata_admission_and_non_capturable_ep() {
    use gigachess::fen::parse_fen_allow_illegal;
    for fen in [
        "k7/8/8/6P1/8/8/8/7K w - f6 0 1",
        "k7/8/8/5nP1/8/8/8/7K w - f6 0 1",
        "k7/8/8/5PP1/8/8/8/7K w - f6 0 1",
        "k7/8/5n2/5pP1/8/8/8/7K w - f6 0 1",
        "k7/8/8/8/6p1/8/8/7K b - f3 0 1",
    ] {
        assert!(parse_fen(fen).is_err(), "{fen}");
        assert!(parse_fen_allow_illegal(fen).is_err(), "{fen}");
    }
    for fen in [
        "k7/8/8/5p2/8/8/8/7K w - f6 0 1",
        "k7/8/8/8/5P2/8/8/7K b - f3 0 1",
    ] {
        let b = parse_fen(fen).unwrap();
        assert!(b.en_passant().is_some());
        assert!(b.legal_en_passant().is_none());
        assert!(b.to_board96().is_ok());
    }
}

#[test]
fn malformed_export_reports_first_bad_ply() {
    let fen = Board::startpos().to_fen();
    let e4 = Move::quiet(Square::new(12), Square::new(28))
        .word()
        .to_le_bytes();
    let bad = Move::quiet(Square::new(12), Square::new(36))
        .word()
        .to_le_bytes();
    assert_eq!(moves2_to_san_movetext(&fen, &[], "*").unwrap(), "*");
    assert_eq!(moves2_to_san_movetext(&fen, &e4, "*").unwrap(), "1. e4 *");
    assert_eq!(
        moves2_to_san_movetext(&fen, &[e4[0], e4[1], 0], "*")
            .unwrap_err()
            .ply,
        1
    );
    assert_eq!(
        moves2_to_san_movetext(&fen, &[bad[0], bad[1], 0], "*")
            .unwrap_err()
            .ply,
        0
    );
    assert!(moves2_to_san_movetext(
        "7k/8/8/8/8/8/8/K6r w - - 0 1",
        &Move::NULL.word().to_le_bytes(),
        "*"
    )
    .is_err());
}

#[test]
fn movetext_delimiters_and_castles_are_independent() {
    let fen = Board::startpos().to_fen();
    let expected = parse_movetext_to_moves2(&fen, "e4 e5").unwrap();
    for text in [
        "1.e4$1{book}e5*",
        "e4(d4; )ignored\n(d5))e5",
        "e4;comment\re5",
    ] {
        assert_eq!(
            parse_movetext_to_moves2(&fen, text).unwrap(),
            expected,
            "{text}"
        );
    }
    for text in ["e4{", "e4(", "e4)", "e4}", "e4$", "e4 (d4 })", "e4 (d4 $)"] {
        assert!(parse_movetext_to_moves2(&fen, text).is_err(), "{text}");
    }
    for (fen, a, b) in [
        ("4k3/8/8/8/8/8/8/R3K3 w Q - 0 1", "1.0-0-0+", "O-O-O"),
        ("r3k3/8/8/8/8/8/8/4K3 b q - 0 1", "1...0-0-0", "O-O-O"),
        ("4k3/8/8/8/8/8/8/RK6 w A - 0 1", "0-0-0", "O-O-O"),
    ] {
        assert_eq!(
            parse_movetext_to_moves2(fen, a).unwrap(),
            parse_movetext_to_moves2(fen, b).unwrap()
        );
    }
}

#[test]
fn native_start_replay_and_stats_preserve_explicit_chess960() {
    use gigachess::{database::position_stats_from, replay::replay_moves2_stream_from};
    let start = parse_fen_with_variant("4k3/8/8/8/8/8/8/RK6 w A - 0 1", Variant::Chess960).unwrap();
    let castle = Move::quiet(Square::new(1), Square::new(0)).word();
    let words = [castle];
    let mut expected = start;
    expected.play(Move::from_word(castle)).unwrap();
    let result = replay_moves2_stream_from(&start, &words);
    assert_eq!(result.moves_played, 1);
    assert_eq!(result.hash, Some(expected.zobrist()));
    let stats = position_stats_from(&start, &[&words]);
    assert_eq!(stats.len(), 2);
    assert_eq!(stats[&expected.zobrist()].sample_ply, 1);
}
