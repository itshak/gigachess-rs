use gigachess::{
    fen::{parse_fen, parse_fen_with_variant},
    Variant,
};
#[test]
fn all_orthodox_rights_match_explicit_chess960_rendering() {
    for mask in 0..16 {
        let rights: String = "KQkq"
            .chars()
            .enumerate()
            .filter_map(|(i, c)| ((mask & (1 << i)) != 0).then_some(c))
            .collect();
        let rights = if rights.is_empty() { "-" } else { &rights };
        for placement in ["r3k2r/8/8/8/8/8/8/R3K2R", "rr2k1rr/8/8/8/8/8/8/RR2K1RR"] {
            for turn in ["w", "b"] {
                let fen = format!("{placement} {turn} {rights} - 65535 65535");
                let ordinary = parse_fen_with_variant(&fen, Variant::Standard).unwrap();
                let explicit = parse_fen_with_variant(&fen, Variant::Chess960).unwrap();
                assert_eq!(ordinary.to_fen(), fen);
                assert_eq!(ordinary.to_fen(), explicit.to_fen());
                assert_eq!(
                    parse_fen(&ordinary.to_fen()).unwrap().to_board96().unwrap(),
                    ordinary.to_board96().unwrap()
                );
            }
        }
    }
}
