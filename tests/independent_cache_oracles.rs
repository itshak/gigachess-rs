use gigachess::{
    database::moves2_to_san_movetext,
    fen::{parse_fen, parse_fen_with_variant},
    Board, Move, Square, Variant,
};

#[test]
fn invalid_export_input_returns_error_in_both_profiles() {
    let word = Move::quiet(Square::new(12), Square::new(36)).word();
    assert!(moves2_to_san_movetext(&Board::startpos().to_fen(), &word.to_le_bytes(), "*").is_err());
}
#[test]
fn strict_castling_needs_back_rank() {
    assert!(parse_fen("4k3/8/8/8/8/8/4K2R/8 w H - 0 1").is_err());
}

#[test]
fn identical_logical_boards_round_trip_the_promised_caches() {
    let mut state = 0x5be0cd19137e2179u64;
    for (fen, variant) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 65535 65535",
            Variant::Standard,
        ),
        (
            "4k3/8/8/8/8/8/8/R1K2R2 w AF - 65535 65535",
            Variant::Chess960,
        ),
        (
            "4k3/P7/8/3pP3/8/8/8/4K3 w - d6 65535 65535",
            Variant::Standard,
        ),
    ] {
        let mut b = parse_fen_with_variant(fen, variant).unwrap();
        for _ in 0..80 {
            let before = b.to_board96().unwrap();
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            for &m in &moves {
                let mut full = b;
                full.play(m).unwrap();
                let wire = full.to_board96().unwrap();
                for lane in 0..9 {
                    let mut c = b;
                    let u = match lane {
                        0 => c.make_move_unchecked(m),
                        1 => c.make_move_hashed(m),
                        2 => c.make_move_checkered(m),
                        3 => c.make_move_fast(m),
                        4 => c.make_move_perft(m),
                        5 => c.play(m).unwrap(),
                        6 => c.play_hashed(m).unwrap(),
                        7 => c.play_checkered(m).unwrap(),
                        _ => c.play_fast(m).unwrap(),
                    };
                    if [0, 1, 5, 6].contains(&lane) {
                        assert_eq!(c.zobrist(), full.zobrist_full());
                    }
                    if [0, 2, 4, 5, 7].contains(&lane) {
                        assert_eq!(
                            c.checkers_bb(),
                            full.attackers_to(
                                full.king_square(full.turn()).index() as u8,
                                full.turn().other(),
                                full.occupied()
                            )
                        );
                    }
                    let mut restored = c;
                    restored.refresh_caches().unwrap();
                    let after = restored.to_board96().unwrap();
                    if lane == 4 {
                        assert_eq!(before[74..78], after[74..78]);
                        assert_eq!(wire[..74], after[..74]);
                        assert_eq!(wire[78..], after[78..]);
                    } else {
                        assert_eq!(wire, after);
                    }
                    match lane {
                        3 | 8 => c.unmake_move_fast(m, u),
                        4 => c.unmake_move_perft(m, u),
                        _ => c.unmake_move(m, u),
                    }
                    assert_eq!(c.to_board96().unwrap(), before);
                }
            }
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            b.play(moves[state as usize % moves.len()]).unwrap();
        }
    }
}
