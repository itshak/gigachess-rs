use gigachess::{
    fen::parse_fen,
    see::{self, ExchangeMode, MaterialValues},
    Board, Square,
};
fn main() {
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
    for mut board in starts {
        for _ in 0..48 {
            for v in values {
                for mode in [ExchangeMode::Legal, ExchangeMode::Geometric] {
                    for t in 0..64 {
                        let target = Square::new(t);
                        let exact = see::evaluate_square(&board, target, v, mode);
                        println!("{:016x}|{v:?}|{mode:?}|{t}|{exact:?}", board.zobrist());
                    }
                    for mv in board.legal_moves() {
                        println!("{:04x}|{:?}", mv.word(), see::evaluate(&board, mv, v, mode));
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
