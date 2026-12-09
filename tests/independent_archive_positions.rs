use gigachess::{fen::parse_fen_with_variant, Board, Move, Square, Variant};
use shakmaty::{fen::Fen, CastlingMode, Chess, Position};

#[test]
fn castling_from_check_agrees_with_move_generation_and_oracle() {
    for (fen, k, r) in [
        ("7k/8/8/8/8/8/8/RK5r w A - 0 1", 1, 0),
        ("rk5R/8/8/8/8/8/8/7K b a - 0 1", 57, 56),
    ] {
        let b = parse_fen_with_variant(fen, Variant::Chess960).unwrap();
        let other: Chess = Fen::from_ascii(fen.as_bytes())
            .unwrap()
            .into_position(CastlingMode::Chess960)
            .unwrap();
        assert!(other.is_check());
        assert!(other.legal_moves().iter().all(|m| !m.is_castle()));
        let m = Move::quiet(Square::new(k), Square::new(r));
        assert!(!b.legal_moves().contains(&m));
        let mut c = b;
        assert!(!b.is_legal(m), "{fen}");
        assert!(c.play(m).is_err());
        assert!(c.play_fast(m).is_err());
        assert!(c.play_hashed(m).is_err());
        assert!(c.play_checkered(m).is_err());
        assert!(gigachess::san::san_to_move(&b, "O-O-O").is_none());

        assert_eq!(b.to_board96(), c.to_board96());
    }
}

#[test]
fn structural_mutations_either_reject_or_round_trip_exactly() {
    let payload = Board::startpos().to_board96().unwrap();
    for i in 0..payload.len() {
        for v in 0..=255 {
            let mut mutated = payload;
            mutated[i] = v;
            if let Ok(b) = Board::from_board96(&mutated) {
                assert_eq!(b.to_board96().unwrap(), mutated);
                assert_eq!(b.zobrist(), b.zobrist_full());
                assert_eq!(
                    b.checkers_bb(),
                    b.attackers_to(
                        b.king_square(b.turn()).index() as u8,
                        b.turn().other(),
                        b.occupied()
                    )
                );
            }
        }
    }
}
