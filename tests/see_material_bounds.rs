use gigachess::{
    fen::parse_fen,
    see::{self, ExchangeMode, MaterialValues},
    Board, Move, Role, Square,
};

#[test]
fn threshold_matches_exact_for_extreme_and_nonstandard_material_values() {
    let values = [
        MaterialValues::default(),
        MaterialValues {
            pawn: 0,
            knight: 0,
            bishop: 0,
            rook: 0,
            queen: 0,
        },
        MaterialValues {
            pawn: 65535,
            knight: 1,
            bishop: 0,
            rook: 32768,
            queen: 2,
        },
        MaterialValues {
            pawn: 1,
            knight: 65535,
            bishop: 65535,
            rook: 65535,
            queen: 65535,
        },
    ];
    let mut starts = vec![Board::startpos()];
    for fen in [
        "4k3/8/4p3/3p4/2P1P3/8/8/4K3 w - - 0 1",
        "1r5k/P7/8/8/8/8/8/7K w - - 0 1",
        "k7/8/8/5pP1/8/8/8/7K w - f6 0 1",
        "4k3/8/2n1r3/3p4/2PQP3/8/8/4K3 w - - 0 1",
        "7k/8/8/8/8/8/p7/1R5K b - - 0 1",
    ] {
        starts.push(parse_fen(fen).unwrap());
    }
    let mut seed = 0x913ed79au32;
    for start in starts {
        let mut board = start;
        for _ in 0..32 {
            for v in values {
                for mode in [ExchangeMode::Legal, ExchangeMode::Geometric] {
                    for t in 0..64 {
                        let target = Square::new(t);
                        let exact = see::evaluate_square(&board, target, v, mode);
                        for threshold in [i32::MIN, -65536, -1, 0, 1, 65536, i32::MAX] {
                            assert_eq!(
                                see::evaluate_square_at_least(&board, target, v, mode, threshold),
                                exact.map(|x| x >= threshold)
                            );
                        }
                        let mut froms =
                            gigachess::geometry::geometric_attackers(&board, target, board.turn());
                        while froms != 0 {
                            let from = Square::new(froms.trailing_zeros() as u8);
                            froms &= froms - 1;
                            for promotion in [
                                None,
                                Some(Role::Knight),
                                Some(Role::Bishop),
                                Some(Role::Rook),
                                Some(Role::Queen),
                            ] {
                                let m = Move::new(from, target, promotion);
                                let exact = see::evaluate(&board, m, v, mode);
                                for threshold in [i32::MIN, -1, 0, 1, 65536, i32::MAX] {
                                    assert_eq!(
                                        see::evaluate_at_least(&board, m, v, mode, threshold),
                                        exact.map(|x| x >= threshold)
                                    );
                                }
                            }
                        }
                    }
                }
            }
            let moves = board.legal_moves();
            if moves.is_empty() {
                break;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            board.play(moves[seed as usize % moves.len()]).unwrap();
        }
    }
}
