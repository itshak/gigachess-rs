use gigachess::{fen::parse_fen_allow_illegal, Color, Square};
fn placement(side: Color, king: usize, rooks: &[usize]) -> String {
    let mut rank = ['1'; 8];
    rank[king] = if side == Color::White { 'K' } else { 'k' };
    for &r in rooks {
        rank[r] = if side == Color::White { 'R' } else { 'r' };
    }
    let rank: String = rank.iter().collect();
    // Keep the opposite king off the rook file so the exact Board96
    // witness is a playable position, not merely an analysis setup.
    let other_file = (0..8).find(|f| !rooks.contains(f)).unwrap();
    let mut other = ['1'; 8];
    other[other_file] = if side == Color::White { 'k' } else { 'K' };
    let other: String = other.iter().collect();
    if side == Color::White {
        format!("{other}/8/8/8/8/8/8/{rank}")
    } else {
        format!("{rank}/8/8/8/8/8/8/{other}")
    }
}
#[test]
fn all_home_rank_king_rook_pairs_and_notations() {
    for color in [Color::White, Color::Black] {
        for k in 0..8 {
            for r in 0..8 {
                if k == r {
                    continue;
                }
                let p = placement(color, k, &[r]);
                let side = if color == Color::White { "w" } else { "b" };
                let file = ((if color == Color::White { b'A' } else { b'a' }) + r as u8) as char;
                let letter = match (color, r > k) {
                    (Color::White, true) => 'K',
                    (Color::White, false) => 'Q',
                    (Color::Black, true) => 'k',
                    (Color::Black, false) => 'q',
                };
                let a = parse_fen_allow_illegal(&format!("{p} {side} {file} - 0 1")).unwrap();
                let b = parse_fen_allow_illegal(&format!("{p} {side} {letter} - 0 1")).unwrap();
                assert_eq!(a.to_board96().unwrap(), b.to_board96().unwrap());
                let right = (if color == Color::White { 0 } else { 2 }) + u8::from(r < k);
                assert_eq!(a.castling_rights(), 1 << right);
                assert_eq!(
                    a.castling_rook_square(right),
                    Square::new((if color == Color::White { 0 } else { 56 }) + r as u8)
                );
                assert!(
                    parse_fen_allow_illegal(&format!("{p} {side} {letter}{file} - 0 1")).is_err()
                );
                let opposite = match letter {
                    'K' => 'Q',
                    'Q' => 'K',
                    'k' => 'q',
                    _ => 'k',
                };
                assert!(parse_fen_allow_illegal(&format!("{p} {side} {opposite} - 0 1")).is_err());
            }
        }
    }
}
#[test]
fn outermost_rooks_and_explicit_inner_rooks_are_distinguished() {
    for (fen, outer, inner, expected_outer, expected_inner) in [
        ("4k3/8/8/8/8/8/8/1K1R3R w", "K", "D", 7, 3),
        ("4k3/8/8/8/8/8/8/R2R2K1 w", "Q", "D", 0, 3),
        ("1k1r3r/8/8/8/8/8/8/4K3 b", "k", "d", 63, 59),
        ("r2r2k1/8/8/8/8/8/8/4K3 b", "q", "d", 56, 59),
    ] {
        let a = parse_fen_allow_illegal(&format!("{fen} {outer} -")).unwrap();
        let b = parse_fen_allow_illegal(&format!("{fen} {inner} -")).unwrap();
        let bit = a.castling_rights().trailing_zeros() as u8;
        assert_eq!(a.castling_rook_square(bit), Square::new(expected_outer));
        assert_eq!(b.castling_rook_square(bit), Square::new(expected_inner));
        assert!(parse_fen_allow_illegal(&format!("{fen} {outer}{inner} -")).is_err());
    }
}
#[test]
fn off_rank_and_missing_rook_remain_invalid() {
    for fen in [
        "4k3/8/8/8/8/8/4K2R/8 w K -",
        "4k3/8/8/8/8/8/4K2R/8 w H -",
        "8/4k2r/8/8/8/8/8/4K3 b k -",
        "8/4k2r/8/8/8/8/8/4K3 b h -",
        "4k3/8/8/8/8/8/8/4K3 w K -",
        "4k3/8/8/8/8/8/8/4K3 w H -",
    ] {
        assert!(parse_fen_allow_illegal(fen).is_err(), "{fen}");
    }
}
