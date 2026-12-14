// SPDX-License-Identifier: MIT
use gigachess::{
    fen::{parse_fen, parse_fen_with_variant},
    reach::castling_rights_unreachable_from,
    Board, ReachSignature, Variant,
};

#[test]
fn distinct_roles_cannot_spend_same_pawn_twice() {
    let current = parse_fen("4k3/8/8/8/8/8/P7/RNB1K3 w - - 0 1").unwrap();
    let target = parse_fen("4k3/8/8/8/8/8/8/1NB1KBN1 w - - 0 1").unwrap();
    let sig = ReachSignature::from_board(&target);
    assert!(sig.unreachable_from(&current));
    // Every individual role deficit is <= one, but together N+B need two promotions.
    assert_eq!(sig.white_men, 5);
    assert_eq!(sig.white_pawns, 0);
    let feasible = parse_fen("4k3/8/8/8/8/8/8/RNB1K1N1 w - - 0 1").unwrap();
    assert!(!ReachSignature::from_board(&feasible).unreachable_from(&current));
}

#[test]
fn castling_right_identity_is_monotone() {
    let target =
        parse_fen_with_variant("4k3/8/8/8/8/8/8/4KR1R w F - 0 1", Variant::Chess960).unwrap();
    let current =
        parse_fen_with_variant("4k3/8/8/8/8/8/8/4KR1R w H - 0 1", Variant::Chess960).unwrap();
    assert_eq!(target.castling_rights(), current.castling_rights());
    assert!(castling_rights_unreachable_from(&target, &current));
    assert!(!castling_rights_unreachable_from(&target, &target));
    let no_rights =
        parse_fen_with_variant("4k3/8/8/8/8/8/8/4KR1R w - - 0 1", Variant::Chess960).unwrap();
    assert!(castling_rights_unreachable_from(&target, &no_rights));
    assert!(!castling_rights_unreachable_from(&no_rights, &target));
    let standard = parse_fen("4k3/8/8/8/8/8/8/4KR1R w K - 0 1").unwrap();
    assert!(!castling_rights_unreachable_from(&target, &standard));
}

#[test]
fn no_castling_right_false_exclusion_on_legal_successors() {
    let mut rng = 0x8f6a4e1babc01234u64;
    for start in [
        Board::startpos(),
        parse_fen_with_variant("4k3/8/8/8/8/8/8/4KR1R w F - 0 1", Variant::Chess960).unwrap(),
    ] {
        for _ in 0..100 {
            let mut board = start;
            let mut history = vec![board];
            for _ in 0..80 {
                let moves = board.legal_moves();
                if moves.is_empty() {
                    break;
                }
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let mv = moves[rng as usize % moves.len()];
                board.play(mv).unwrap();
                for prev in &history {
                    assert!(!castling_rights_unreachable_from(&board, prev));
                    assert!(!ReachSignature::from_board(&board).unreachable_from(prev));
                }
                history.push(board);
            }
        }
    }
}
