use gigachess::{
    fen::parse_fen,
    see::{self, ExchangeMode, MaterialValues},
    Board, Square,
};
#[test]
fn square_and_threshold_match_all_individual_captures() {
    let mut starts = vec![Board::startpos()];
    for fen in [
        "4k3/P7/8/3pP3/8/8/8/4K3 w - d6 17 42",
        "1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1",
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
        "4k3/8/2n1r3/3p4/2PQP3/8/8/4K3 w - - 0 1",
    ] {
        starts.push(parse_fen(fen).unwrap());
    }
    let mut seed = 0x913ed79au32;
    for start in starts {
        let mut b = start;
        for _ in 0..64 {
            for mode in [ExchangeMode::Legal, ExchangeMode::Geometric] {
                for sq in 0..64 {
                    let target = Square::new(sq);
                    let values = MaterialValues::default();
                    let mut expected = None;
                    for from in 0..64 {
                        for promotion in [
                            None,
                            Some(gigachess::Role::Queen),
                            Some(gigachess::Role::Rook),
                            Some(gigachess::Role::Bishop),
                            Some(gigachess::Role::Knight),
                        ] {
                            let mv = gigachess::Move::new(Square::new(from), target, promotion);
                            if let Some(v) = see::evaluate(&b, mv, values, mode) {
                                expected = Some(expected.map_or(v, |old: i32| old.max(v)));
                            }
                        }
                    }
                    assert_eq!(
                        see::evaluate_square(&b, target, values, mode),
                        expected,
                        "{} {target}",
                        b.to_fen()
                    );
                    for threshold in [-100, 0, 100, 500] {
                        assert_eq!(
                            see::evaluate_square_at_least(&b, target, values, mode, threshold),
                            expected.map(|v| v >= threshold)
                        );
                    }
                }
            }
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            b.play(moves[seed as usize % moves.len()]).unwrap();
        }
    }
}
