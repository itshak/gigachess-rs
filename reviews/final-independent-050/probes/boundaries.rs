use gigachess::{fen::{parse_fen, parse_fen_with_variant}, database::{parse_movetext_to_moves2, moves2_to_san_movetext}, san, Board, Move, Square, Variant};

#[test]
fn incomplete_word_is_an_error() {
    assert!(moves2_to_san_movetext(&Board::startpos().to_fen(), &[0], "*").is_err());
}
#[test]
fn castle_spellings_agree_at_both_entry_points() {
    let fen = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
    let board = parse_fen(fen).unwrap();
    assert_eq!(san::san_to_move(&board, "0-0"), san::san_to_move(&board, "O-O"));
    assert_eq!(parse_movetext_to_moves2(fen, "0-0"), parse_movetext_to_moves2(fen, "O-O"));
}
#[test]
fn attached_pgn_annotations_are_token_boundaries() {
    let fen = Board::startpos().to_fen();
    let expected = parse_movetext_to_moves2(&fen, "e4 e5").unwrap();
    for input in ["1.e4{book} e5", "e4$1 e5", "e4 (d4 ; ) ignored\n d5) e5"] {
        assert_eq!(parse_movetext_to_moves2(&fen, input), Ok(expected.clone()), "{input}");
    }
}
#[test]
fn checked_play_needs_an_ep_victim() {
    let fen = "k7/8/8/6P1/8/8/8/7K w - f6 0 1";
    assert!(parse_fen_with_variant(fen, Variant::Standard).is_err());
    if let Ok(mut b) = parse_fen(fen) {
        let m = Move::quiet(Square::from_alg("g5").unwrap(), Square::from_alg("f6").unwrap());
        assert!(b.play(m).is_err());
    }
}
#[test]
fn initialized_prefix_survives_bulk_overflow() {
    use gigachess::movegen::{MoveList, MoveSink};
    let mut list = MoveList::new();
    list.push_pawn_promotions_offset(u64::MAX, 0);
    let before = list.as_slice().to_vec();
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| list.push_targets(0, 7))).is_err());
    assert_eq!(list.into_arrayvec().as_slice(), before);
}
