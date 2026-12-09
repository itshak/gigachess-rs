// Cross-language FIDE repetition/Polyglot distinction; same FENs as the JS
// maintenance-regression suite. Do not change Polyglot key semantics.
use gigachess::fen::parse_fen;
use gigachess::moves::Move;
use gigachess::{Board, Square};

fn sq(name: &str) -> Square {
    Square::from_alg(name).unwrap()
}

#[test]
fn polyglot_hash_stays_unchanged_but_ep_repetition_is_legal_only() {
    let without = parse_fen("k3r3/8/8/3pP3/8/8/8/4K3 w - - 0 1").unwrap();
    let with = parse_fen("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
    assert_ne!(
        with.zobrist(),
        without.zobrist(),
        "Polyglot includes pseudo-legal EP"
    );
    assert_eq!(
        with.repetition_key(),
        without.repetition_key(),
        "FIDE repetition ignores pinned EP"
    );
    let legal_ep = parse_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
    let legal_no = parse_fen("4k3/8/8/3pP3/8/8/8/4K3 w - - 0 1").unwrap();
    assert_ne!(legal_ep.repetition_key(), legal_no.repetition_key());
    let phantom = parse_fen("8/8/8/8/P7/8/8/K6k b - a3 0 1").unwrap();
    let none = parse_fen("8/8/8/8/P7/8/8/K6k b - - 0 1").unwrap();
    assert_eq!(phantom.repetition_key(), none.repetition_key());
}

#[test]
fn packed_move_castling_and_polyglot_start_are_preserved() {
    let mut board = Board::startpos();
    assert_eq!(board.repetition_key(), 0x463b_9618_1691_fc9c);
    let e4 = Move::new(sq("e2"), sq("e4"), None);
    assert_eq!(e4.word(), 12 | (28 << 6));
    board.play(e4).unwrap();
    assert_eq!(board.zobrist(), 0x823c_9b50_fd11_4196);
    let castle = parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    assert!(castle
        .legal_moves()
        .iter()
        .any(|m| m.from() == sq("e1") && m.to() == sq("h1")));
    assert!(castle
        .legal_moves()
        .iter()
        .any(|m| m.from() == sq("e1") && m.to() == sq("a1")));
}

#[test]
fn fen_rejects_extra_fields_bad_side_and_opposite_check() {
    let base = "4k3/8/8/8/8/8/8/4K3";
    assert!(parse_fen(&format!("{base} white - - 0 1")).is_err());
    assert!(parse_fen(&format!("{base} w - - 0 1 extra")).is_err());
    let impossible = "4k3/8/8/8/8/8/4R3/4K3 w - - 0 1";
    assert!(parse_fen(impossible).is_err());
    assert!(gigachess::fen::parse_fen_allow_illegal(impossible).is_ok());
    assert!(parse_fen(&format!("{base} w - - 200 1")).is_ok());
}

#[test]
fn js_rust_shared_golden_position_keys_and_packed_moves() {
    for line in include_str!("data/position-keys-v1.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let id = fields.next().unwrap();
        let _variant = fields.next().unwrap();
        let fen = fields.next().unwrap();
        let polyglot = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let repetition = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let b = parse_fen(fen).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(b.zobrist(), polyglot, "{id}: polyglot");
        assert_eq!(b.repetition_key(), repetition, "{id}: repetition");
    }
    for line in include_str!("data/moves2-v1.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let id = fields.next().unwrap();
        let from = fields.next().unwrap().parse::<u8>().unwrap();
        let to = fields.next().unwrap().parse::<u8>().unwrap();
        let promotion = fields.next().unwrap().parse::<u8>().unwrap();
        let expected = u16::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let role = match promotion {
            0 => None,
            1 => Some(gigachess::Role::Knight),
            2 => Some(gigachess::Role::Bishop),
            3 => Some(gigachess::Role::Rook),
            4 => Some(gigachess::Role::Queen),
            15 => None,
            _ => panic!("unexpected promotion {id}"),
        };
        let actual = if id == "null" {
            Move::NULL.word()
        } else {
            Move::new(Square::new(from), Square::new(to), role).word()
        };
        assert_eq!(actual, expected, "{id}");
    }
}

#[test]
fn legal_ep_matches_full_legal_move_oracle() {
    use gigachess::{fen::parse_fen_with_variant, Role, Variant};
    for (fen, expected) in [
        ("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", None),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", Some(sq("d6"))),
        ("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1", None),
        ("4k3/8/8/3pP3/4K3/8/8/8 w - d6 0 1", Some(sq("d6"))),
        ("4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 1", Some(sq("d3"))),
        ("8/8/8/8/P7/8/8/K6k b - a3 0 1", None),
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", None),
    ] {
        for variant in [Variant::Standard, Variant::Chess960] {
            let b = parse_fen_with_variant(fen, variant).unwrap();
            let oracle = b.en_passant().filter(|target| {
                b.legal_moves().iter().any(|m| {
                    m.to() == *target
                        && m.from().file() != target.file()
                        && b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)
                })
            });
            assert_eq!(oracle, expected, "{fen} {variant:?}");
            assert_eq!(b.legal_en_passant(), oracle);
        }
    }
}

#[test]
fn independent_ep_movegen_acceptance() {
    use gigachess::{fen::parse_fen_with_variant, Board, Role, Variant};
    fn expected(b: &Board) -> Option<gigachess::Square> {
        let t = b.en_passant()?;
        b.legal_moves()
            .iter()
            .any(|m| {
                m.to() == t
                    && m.from().file() != t.file()
                    && b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)
                    && b.piece_at(t).is_none()
            })
            .then_some(t)
    }
    let mut checked = 0;
    let mut with_ep = 0;
    let mut legal_ep = 0;
    let mut check = |b: &Board| {
        let e = expected(b);
        assert_eq!(b.legal_en_passant(), e, "{}", b.to_fen());
        checked += 1;
        with_ep += usize::from(b.en_passant().is_some());
        legal_ep += usize::from(e.is_some());
    };
    for (fen, yes) in [
        ("k7/8/8/5pP1/8/8/8/7K w - f6 0 1", true),
        ("k7/8/8/r4pPK/8/8/8/8 w - f6 0 1", false),
        ("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", false),
        ("k3r3/8/8/2PpP3/8/8/8/4K3 w - d6 0 1", true),
        ("k7/8/8/3pP3/4K3/8/8/8 w - d6 0 1", true),
        ("8/8/8/4k3/3Pp3/8/8/K7 b - d3 0 1", true),
        ("8/8/8/8/R4Ppk/8/8/K7 b - f3 0 1", false),
        ("4k3/8/8/8/3Pp3/8/8/K3R3 b - d3 0 1", false),
        ("k7/8/8/5p2/8/8/8/7K w - f6 0 1", false),
        ("k7/8/8/8/8/8/8/7K w - - 0 1", false),
    ] {
        for variant in [Variant::Standard, Variant::Chess960] {
            let b = parse_fen_with_variant(fen, variant).unwrap();
            assert_eq!(expected(&b).is_some(), yes, "{fen}");
            check(&b);
        }
    }
    let mut seed = 0x612e7f332a9b5d23u64;
    for (fen, variant) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            Variant::Standard,
        ),
        (
            "nbrknrbq/pppppppp/8/8/8/8/PPPPPPPP/NBRKNRBQ w KQkq - 0 1",
            Variant::Chess960,
        ),
    ] {
        for _ in 0..16 {
            let mut b = parse_fen_with_variant(fen, variant).unwrap();
            for _ in 0..96 {
                check(&b);
                let m = b.legal_moves();
                // Check every available double push, not just sampled moves.
                for &mv in &m {
                    if b.piece_at(mv.from()).is_some_and(|p| p.role == Role::Pawn)
                        && mv.from().rank().abs_diff(mv.to().rank()) == 2
                    {
                        let mut a = b;
                        a.play(mv).unwrap();
                        check(&a);
                    }
                }
                if m.is_empty() {
                    break;
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                b.play(m[seed as usize % m.len()]).unwrap();
            }
        }
    }
    assert!(with_ep > 100 && legal_ep > 10);
    eprintln!("EP oracle: {checked} positions, {with_ep} with EP target, {legal_ep} legal EP");
}
