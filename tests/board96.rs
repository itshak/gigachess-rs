use gigachess::{fen::parse_fen, Board, Board96Error, Move, BOARD96_SIZE};
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn board96_shared_vectors() {
    let mut rows = Vec::new();
    for line in include_str!("data/replay-state-v1.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let mut b = parse_fen(fields[1]).unwrap();
        let initial = b.to_board96().unwrap();
        let word = u16::from_str_radix(fields[3], 16).unwrap();
        let mv = Move::from_word(word);
        let undo = b.play(mv).unwrap();
        let after = b.to_board96().unwrap();
        assert_eq!(b.zobrist(), u64::from_str_radix(fields[5], 16).unwrap());
        for (board, bytes) in [(parse_fen(fields[1]).unwrap(), initial), (b, after)] {
            let mut unaligned = [0u8; 97];
            unaligned[1..].copy_from_slice(&bytes);
            let roundtrip = Board::from_board96(&unaligned[1..]).unwrap();
            assert_eq!(roundtrip.to_board96().unwrap(), bytes);
            assert_eq!(roundtrip.to_fen(), board.to_fen());
            assert_eq!(roundtrip.legal_moves(), board.legal_moves());
        }
        if mv.is_null() {
            b.unmake_null_move(undo);
        } else {
            b.unmake_move(mv, undo);
        }
        assert_eq!(b.to_board96().unwrap(), initial);
        rows.push(format!(
            "{}\t{}\t{}\t{}\t{}",
            fields[0],
            fields[1],
            fields[3],
            hex(&initial),
            hex(&after)
        ));
    }
    let output = format!(
        "# case\tstart FEN\tmoves2 hex\tbefore Board96 hex\tafter Board96 hex\n{}\n",
        rows.join("\n")
    );
    if std::env::var_os("UPDATE_BOARD96_FIXTURES").is_some() {
        std::fs::write("tests/data/board96-v1.tsv", output).unwrap();
    } else {
        assert_eq!(
            output,
            std::fs::read_to_string("tests/data/board96-v1.tsv").unwrap()
        );
    }
}

#[test]
fn corruption_and_atomicity() {
    let b = Board::startpos();
    let bytes = b.to_board96().unwrap();
    assert_eq!(bytes.len(), BOARD96_SIZE);
    for (offset, value, expected) in [
        (70, 2, Board96Error::Turn),
        (73, 1, Board96Error::Reserved),
        (79, 1, Board96Error::Reserved),
        (78, 2, Board96Error::Variant),
        (64, 255, Board96Error::Kings),
        (71, 128, Board96Error::Castling),
        (72, 64, Board96Error::EnPassant),
        (76, 0, Board96Error::Clocks),
    ] {
        let mut bad = bytes;
        bad[offset] = value;
        assert_eq!(Board::from_board96(&bad), Err(expected));
    }
    let mut bad = bytes;
    bad[80] ^= 1;
    assert_eq!(Board::from_board96(&bad), Err(Board96Error::Hash));
    let mut bad = bytes;
    bad[88] ^= 1;
    assert_eq!(Board::from_board96(&bad), Err(Board96Error::Checkers));
    let mut bad = bytes;
    bad[48] ^= 1;
    assert_eq!(Board::from_board96(&bad), Err(Board96Error::Masks));
    assert_eq!(Board::from_board96(&bytes[..95]), Err(Board96Error::Length));
    let mut out = [0x55; 96];
    assert!(Board::empty().encode_board96_into(&mut out).is_err());
    assert_eq!(out, [0x55; 96]);
}

#[test]
fn saturating_clocks_restore_exactly() {
    for full in [65534, 65535] {
        for half in [65534, 65535] {
            for turn in ["w", "b"] {
                let b =
                    parse_fen(&format!("4k3/8/8/8/8/8/8/4K3 {turn} - - {half} {full}")).unwrap();
                for mv in b
                    .legal_moves()
                    .into_iter()
                    .chain(std::iter::once(Move::from_word(0xffff)))
                {
                    let mut c = b;
                    let undo = c.play(mv).unwrap();
                    assert_eq!(c.halfmove_clock(), 65535);
                    assert_eq!(c.fullmove_number(), if turn == "b" { 65535 } else { full });
                    assert!(c.to_board96().is_ok());
                    if mv.is_null() {
                        c.unmake_null_move(undo)
                    } else {
                        c.unmake_move(mv, undo)
                    }
                    assert_eq!(c, b);
                }
            }
        }
    }
}

#[test]
fn direct_fields_import_without_fen() {
    use gigachess::{Board96Fields, Color, Role};
    let board = Board::startpos();
    let colors = [board.occ_color(Color::Black), board.occ_color(Color::White)];
    let roles = [
        Role::Pawn,
        Role::Knight,
        Role::Bishop,
        Role::Rook,
        Role::Queen,
        Role::King,
    ]
    .map(|r| board.piece_bb(Color::Black, r) | board.piece_bb(Color::White, r));
    let fields = Board96Fields {
        roles,
        colors,
        kings: [60, 4],
        castling_rooks: [7, 0, 63, 56],
        turn: Color::White,
        rights: 15,
        ep: 255,
        halfmove: 0,
        fullmove: 1,
        chess960: false,
    };
    assert_eq!(Board::from_board96_fields(fields).unwrap(), board);
    let bad = Board96Fields {
        colors: [colors[0], colors[0]],
        ..fields
    };
    assert_eq!(Board::from_board96_fields(bad), Err(Board96Error::Masks));
}

#[test]
fn explicit_inner_rook_survives_fen_and_binary() {
    let b = parse_fen("4k3/8/8/8/8/8/8/4KR1R w F - 0 1").unwrap();
    let fen = b.to_fen();
    assert_eq!(fen, "4k3/8/8/8/8/8/8/4KR1R w F - 0 1");
    assert_eq!(
        parse_fen(&fen).unwrap().to_board96().unwrap(),
        b.to_board96().unwrap()
    );
}

#[test]
fn logical_board_equality_and_explicit_cache_transition() {
    let mut full = Board::startpos();
    let mut fast = full;
    let mv = gigachess::Move::quiet(
        gigachess::Square::from_coords(4, 1),
        gigachess::Square::from_coords(4, 3),
    );
    full.play(mv).unwrap();
    fast.play_fast(mv).unwrap();
    assert_eq!(full, fast);
    assert_ne!(fast.zobrist(), full.zobrist());
    fast.refresh_caches().unwrap();
    assert_eq!(full.to_board96().unwrap(), fast.to_board96().unwrap());
}

#[test]
fn validated_square_construction_and_move_list_reuse() {
    use gigachess::{Square, Move};
    use gigachess::movegen::{MoveList, MoveSink};
    assert_eq!(Square::try_new(63).unwrap().index(), 63);
    assert!(Square::try_new(64).is_none());
    assert!(Square::try_new(255).is_none());
    let mv = Move::quiet(Square::new(12), Square::new(28));
    let mut list = MoveList::new();
    list.push_one(mv);
    assert_eq!(list.as_slice(), &[mv]);
    list.clear();
    assert!(list.is_empty());
    list.push_one(mv);
    assert_eq!(list.into_arrayvec().as_slice(), &[mv]);
}
