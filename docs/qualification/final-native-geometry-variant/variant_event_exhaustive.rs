// SPDX-License-Identifier: MIT
use gigachess::{
    fen::parse_fen_with_variant,
    move_event::{MoveAction, MoveEvent},
    Board, Color, Move, Piece, Role, Square, Variant,
};

fn rank(pieces: &[(u8, char)]) -> String {
    let mut s = String::new();
    let mut empty = 0u32;
    for f in 0..8 {
        if let Some((_, p)) = pieces.iter().find(|(i, _)| *i == f) {
            if empty != 0 {
                s.push(char::from_digit(empty, 10).unwrap());
                empty = 0;
            }
            s.push(*p);
        } else {
            empty += 1;
        }
    }
    if empty != 0 {
        s.push(char::from_digit(empty, 10).unwrap());
    }
    s
}
fn exhaustive_castling_endpoints() {
    let mut n = 0;
    for color in [Color::White, Color::Black] {
        for k in 0..8 {
            for r in 0..8 {
                if k == r {
                    continue;
                }
                let king_to = if r > k { 6 } else { 2 };
                let rook_to = if r > k { 5 } else { 3 };
                let enemy_file = (0..8).find(|&f| f != r && f != rook_to).unwrap();
                let (bottom, top, side, right, home) = if color == Color::White {
                    (
                        rank(&[(k, 'K'), (r, 'R')]),
                        rank(&[(enemy_file, 'k')]),
                        'w',
                        char::from(b'A' + r),
                        0,
                    )
                } else {
                    (
                        rank(&[(enemy_file, 'K')]),
                        rank(&[(k, 'k'), (r, 'r')]),
                        'b',
                        char::from(b'a' + r),
                        7,
                    )
                };
                let fen = format!("{top}/8/8/8/8/8/8/{bottom} {side} {right} - 0 1");
                let b = parse_fen_with_variant(&fen, Variant::Chess960).unwrap();
                let expected_standard = k == 4 && (r == 0 || r == 7);
                assert_eq!(
                    parse_fen_with_variant(&fen, Variant::Standard).is_ok(),
                    expected_standard,
                    "{fen}"
                );
                let from = Square::from_coords(k, home);
                let encoded_to = Square::from_coords(r, home);
                let to = Square::from_coords(king_to, home);
                let rf = Square::from_coords(rook_to, home);
                let mv = Move::new(from, encoded_to, None);
                let event = MoveEvent::legal(&b, mv).unwrap_or_else(|| panic!("{fen}"));
                assert_eq!(event, MoveEvent::from_validated(&b, mv).unwrap());
                assert_eq!(event.encoded, mv);
                match event.action {
                    MoveAction::Piece {
                        mover,
                        from: f,
                        to: t,
                        resulting_role,
                        captured,
                        castle_rook,
                    } => {
                        assert_eq!(mover, Piece::new(color, Role::King));
                        assert_eq!(f, from);
                        assert_eq!(t, to);
                        assert_eq!(resulting_role, Role::King);
                        assert!(captured.is_none());
                        let rook = castle_rook.unwrap();
                        assert_eq!(rook.from, encoded_to);
                        assert_eq!(rook.to, rf);
                    }
                    _ => panic!("not a castle"),
                }
                let mut after = b;
                let undo = after.play(mv).unwrap();
                assert_eq!(after.occ_color(color), to.bit() | rf.bit());
                assert_eq!(after.king_square(color), to);
                assert_eq!(after.piece_at(rf), Some(Piece::new(color, Role::Rook)));
                assert_eq!(after.castling_rights(), 0);
                assert_eq!(after.variant(), Variant::Chess960);
                after.unmake_move(mv, undo);
                assert_eq!(after.to_board96().unwrap(), b.to_board96().unwrap());
                n += 1;
            }
        }
    }
    println!("castling endpoint cases: {n}");
}

fn exhaustive_words() {
    let mut n = 0;
    for (fen, v) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            Variant::Standard,
        ),
        ("4r1k1/8/8/8/5p2/8/4N3/4K3 w - - 0 1", Variant::Standard),
        ("4r1k1/8/8/8/8/8/8/4K3 w - - 0 1", Variant::Standard),
        ("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1", Variant::Standard),
        ("k7/8/8/5pP1/8/8/8/7K w - f6 0 1", Variant::Standard),
        ("1r5k/P7/8/8/8/8/8/7K w - - 0 1", Variant::Chess960),
        ("7k/8/8/8/8/8/p7/1R5K b - - 0 1", Variant::Chess960),
        ("7k/8/8/8/8/8/8/2RKR3 w Q - 0 1", Variant::Chess960),
    ] {
        let b = parse_fen_with_variant(fen, v).unwrap();
        let mut legal = vec![false; 65536];
        let mut pseudo = vec![false; 65536];
        for m in b.legal_moves() {
            legal[m.word() as usize] = true;
        }
        for m in b.pseudo_legal_moves() {
            pseudo[m.word() as usize] = true;
        }
        // Existing pseudo-list generation already checks EP king safety.
        // The scalar structural predicate intentionally accepts pinned EP.
        // Restore all structurally valid EP words from independent coordinates.
        if let Some(target) = b.en_passant() {
            for f in 0..64 {
                let from = Square(f);
                if b.piece_at(from) == Some(Piece::new(b.turn(), Role::Pawn))
                    && from.file().abs_diff(target.file()) == 1
                    && i16::from(target.rank()) - i16::from(from.rank())
                        == if b.turn() == Color::White { 1 } else { -1 }
                {
                    pseudo[Move::new(from, target, None).word() as usize] = true;
                }
            }
        }
        legal[65535] = !b.in_check();
        pseudo[65535] = true;
        for w in 0..=65535u16 {
            let m = Move::from_word(w);
            assert_eq!(
                MoveEvent::legal(&b, m).is_some(),
                legal[w as usize],
                "legal {fen} {w:04x}"
            );
            assert_eq!(
                MoveEvent::pseudo_legal(&b, m).is_some(),
                pseudo[w as usize],
                "pseudo {fen} {w:04x}"
            );
            n += 2;
        }
    }
    println!("packed word legality comparisons: {n}");
}
fn main() {
    assert_eq!(std::mem::size_of::<Board>(), 96);
    exhaustive_castling_endpoints();
    exhaustive_words();
}
