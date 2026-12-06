// SPDX-License-Identifier: MIT
use gigachess::{
    fen::{parse_fen, parse_fen_with_variant},
    move_event::{MoveAction, MoveEvent},
    Board, Color, Move, Role, Square, Variant,
};

fn sq(s: &str) -> Square {
    Square::from_alg(s).unwrap()
}
fn variant(s: &str) -> Variant {
    match s {
        "standard" => Variant::Standard,
        "chess960" => Variant::Chess960,
        _ => panic!("{s}"),
    }
}
fn role(s: &str) -> Role {
    match s {
        "P" => Role::Pawn,
        "N" => Role::Knight,
        "B" => Role::Bishop,
        "R" => Role::Rook,
        "Q" => Role::Queen,
        "K" => Role::King,
        _ => panic!("{s}"),
    }
}

#[test]
fn explicit_variant_vectors() {
    for row in include_str!("data/explicit-variant-v1.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = row.split('\t').collect();
        let old = parse_fen(f[0]).unwrap();
        assert_eq!(old.is_chess960(), f[3] == "1", "{row}");
        let result = parse_fen_with_variant(f[0], variant(f[1]));
        assert_eq!(result.is_ok(), f[2] == "1", "{row}: {result:?}");
        if let Ok(b) = result {
            assert_eq!(b.variant(), variant(f[1]));
            assert_eq!(b.to_fen(), old.to_fen());
            assert_eq!(b.zobrist(), old.zobrist());
            assert_eq!(b.repetition_key(), old.repetition_key());
            let bytes = b.to_board96().unwrap();
            assert_eq!(bytes[78], u8::from(b.is_chess960()));
            assert_eq!(Board::from_board96(&bytes).unwrap().variant(), b.variant());
            let mut expected = old.to_board96().unwrap();
            expected[78] = bytes[78];
            assert_eq!(bytes, expected);
            assert_eq!(b.legal_moves(), old.legal_moves());
            assert_eq!(b.perft(2), old.perft(2));
            assert_eq!(
                parse_fen_with_variant(&b.to_fen(), b.variant())
                    .unwrap()
                    .to_board96()
                    .unwrap(),
                bytes
            );
        }
    }
    assert_eq!(std::mem::size_of::<Board>(), 96);
    assert_eq!(std::mem::align_of::<Board>(), 32);
    let f = "4k3/8/8/8/8/8/8/4K3 w - - 0 1";
    let a = parse_fen_with_variant(f, Variant::Standard).unwrap();
    let b = parse_fen_with_variant(f, Variant::Chess960).unwrap();
    assert_eq!(a.repetition_key(), b.repetition_key());
    assert_ne!(a.variant(), b.variant());
}

fn verify_after(before: &Board, m: Move) {
    let event = MoveEvent::from_validated(before, m).unwrap();
    assert_eq!(MoveEvent::legal(before, m), Some(event));
    assert_eq!(MoveEvent::pseudo_legal(before, m), Some(event));
    let mut after = *before;
    let undo = after.play(m).unwrap();
    assert_eq!(after.variant(), before.variant());
    assert_eq!(event.side, before.turn());
    assert_eq!(event.encoded, m);
    match event.action {
        MoveAction::Null => {
            assert!(m.is_null());
            assert_eq!(before.occupied(), after.occupied());
            assert_eq!(after.en_passant(), None);
            assert_eq!(
                after.halfmove_clock(),
                before.halfmove_clock().saturating_add(1)
            );
            assert_eq!(
                after.fullmove_number(),
                before
                    .fullmove_number()
                    .saturating_add(u16::from(before.turn() == Color::Black))
            );
        }
        MoveAction::Piece {
            mover,
            from,
            to,
            resulting_role,
            captured,
            castle_rook,
        } => {
            assert_eq!(m.from(), from);
            assert_eq!(before.piece_at(from), Some(mover));
            assert_eq!(
                after.piece_at(to),
                Some(gigachess::Piece::new(mover.color, resulting_role))
            );
            let lost =
                before.occ_color(mover.color.other()) & !after.occ_color(mover.color.other());
            assert_eq!(lost, captured.map_or(0, |c| c.square.bit()));
            if let Some(c) = captured {
                assert_eq!(before.piece_at(c.square), Some(c.piece));
            }
            if let Some(r) = castle_rook {
                assert_eq!(r.from, m.to());
                assert_eq!(
                    after.piece_at(r.to),
                    Some(gigachess::Piece::new(mover.color, Role::Rook))
                );
                assert_eq!(after.king_square(mover.color), to);
                assert!(captured.is_none());
            } else {
                assert_eq!(to, m.to());
            }
        }
    }
    if m.is_null() {
        after.unmake_null_move(undo);
    } else {
        after.unmake_move(m, undo);
    }
    assert_eq!(after.to_board96().unwrap(), before.to_board96().unwrap());
}

#[test]
fn portable_move_event_vectors() {
    for row in include_str!("data/move-event-v1.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = row.split('\t').collect();
        let b = parse_fen_with_variant(f[0], variant(f[1])).unwrap();
        let m = Move::from_word(f[2].parse().unwrap());
        let event = MoveEvent::legal(&b, m).unwrap_or_else(|| panic!("{row}"));
        match event.action {
            MoveAction::Null => assert_eq!(f[3], "-"),
            MoveAction::Piece {
                mover,
                from,
                to,
                resulting_role,
                captured,
                castle_rook,
            } => {
                assert_eq!(mover.role, role(f[3]), "{row}");
                assert_eq!(from, sq(f[4]), "{row}");
                assert_eq!(to, sq(f[5]), "{row}");
                assert_eq!(resulting_role, role(f[6]), "{row}");
                assert_eq!(
                    captured.map(|c| (c.square, c.piece.role)),
                    if f[7] == "-" {
                        None
                    } else {
                        Some((sq(f[7]), role(f[8])))
                    },
                    "{row}"
                );
                assert_eq!(
                    castle_rook.map(|r| (r.from, r.to)),
                    if f[9] == "-" {
                        None
                    } else {
                        Some((sq(f[9]), sq(f[10])))
                    },
                    "{row}"
                );
            }
        }
        verify_after(&b, m);
    }
}

#[test]
fn replay_move_event_oracle() {
    let mut seed = 0x12b3e21f45678cdu64;
    let mut checks = 0;
    for (fen, v) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            Variant::Standard,
        ),
        (
            "nbrknrbq/pppppppp/8/8/8/8/PPPPPPPP/NBRKNRBQ w KQkq - 0 1",
            Variant::Chess960,
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            Variant::Standard,
        ),
    ] {
        for _ in 0..6 {
            let mut b = parse_fen_with_variant(fen, v).unwrap();
            for _ in 0..48 {
                let legal = b.legal_moves();
                for &m in &legal {
                    verify_after(&b, m);
                    checks += 1;
                }
                if b.is_legal(Move::NULL) {
                    verify_after(&b, Move::NULL);
                    checks += 1;
                }
                if legal.is_empty() {
                    break;
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                b.play(legal[seed as usize % legal.len()]).unwrap();
            }
        }
    }
    assert!(checks > 10000);
    eprintln!("Verified {checks} move events against actual make/unmake transitions");
}
#[test]
fn checked_vs_geometric_actions_and_consumer_examples() {
    let b = parse_fen("4r1k1/8/8/8/5p2/8/4N3/4K3 w - - 0 1").unwrap();
    let m = Move::new(sq("e2"), sq("f4"), None);
    assert!(MoveEvent::legal(&b, m).is_none());
    assert!(MoveEvent::pseudo_legal(&b, m).is_some());
    let relations =
        gigachess::geometry::single_blocker_lines(&b, b.king_square(Color::White), Color::Black);
    assert_eq!(relations[0].slider, sq("e8"));
    assert_eq!(relations[0].blocker, sq("e2"));
    let mut b = parse_fen("4k3/8/8/8/4p3/8/8/2N1K3 w - - 0 1").unwrap();
    let m = Move::new(sq("c1"), sq("d3"), None);
    let v = gigachess::see::MaterialValues::default();
    let mode = gigachess::see::ExchangeMode::Legal;
    assert_eq!(gigachess::see::evaluate(&b, m, v, mode), None);
    b.play(m).unwrap();
    assert_eq!(
        gigachess::see::evaluate_square(&b, sq("d3"), v, mode),
        Some(320)
    );
    let checked = parse_fen("4r1k1/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
    assert!(MoveEvent::pseudo_legal(&checked, Move::NULL).is_some());
    assert!(MoveEvent::legal(&checked, Move::NULL).is_none());
    assert!(MoveEvent::legal(&b, Move::from_word(0xeeee)).is_none());
}

#[test]
fn native_after_board_facts() {
    use gigachess::fen::parse_fen;
    // No duplicate post-move representation: the maintained after-board
    // supplies checkers and terminal classification, excluding null passes.
    for (fen, checkers, terminal) in [
        ("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1", 1, true),
        ("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", 0, true),
        ("4k3/8/8/8/8/8/4R3/4K3 b - - 0 1", 1, false),
        ("4k3/8/8/1B6/8/8/4R3/4K3 b - - 0 1", 2, false),
        ("4k3/8/8/8/8/8/8/4K3 b - - 0 1", 0, false),
    ] {
        let b = parse_fen(fen).unwrap();
        assert_eq!(b.checkers_bb().count_ones(), checkers);
        assert_eq!(b.in_check(), checkers > 0);
        assert_eq!(b.count_legal_moves() == 0, terminal);
        assert_eq!(b.legal_moves().is_empty(), terminal);
        assert_eq!(
            b.in_check() && b.count_legal_moves() == 0,
            terminal && checkers > 0
        );
        assert_eq!(
            !b.in_check() && b.count_legal_moves() == 0,
            terminal && checkers == 0
        );
    }
    let b = parse_fen("4k3/8/8/8/8/8/4R3/4K3 w - - 0 1");
    // This FEN attacks the non-moving king and is not playable.
    assert!(b.is_err());
    let mut b = parse_fen("4k3/8/8/8/8/8/3R4/4K3 w - - 0 1").unwrap();
    let m = gigachess::Move::new(
        gigachess::Square::from_alg("d2").unwrap(),
        gigachess::Square::from_alg("e2").unwrap(),
        None,
    );
    assert!(gigachess::move_event::MoveEvent::legal(&b, m).is_some());
    b.play(m).unwrap();
    assert_eq!(
        b.checkers_bb(),
        gigachess::Square::from_alg("e2").unwrap().bit()
    );
}
