// SPDX-License-Identifier: MIT
use gigachess::replay::{replay_moves2_stream_from, ReplayOutcome};
use gigachess::{Board, Move};

fn reference(start: &Board, words: &[u16]) -> ReplayOutcome {
    let mut b = *start;
    for (i, &word) in words.iter().enumerate() {
        if b.play(Move::from_word(word)).is_err() {
            return ReplayOutcome {
                hash: None,
                moves_played: i,
            };
        }
    }
    ReplayOutcome {
        hash: Some(b.zobrist()),
        moves_played: words.len(),
    }
}

fn parity(start: &Board, words: &[u16]) {
    assert_eq!(
        replay_moves2_stream_from(start, words),
        reference(start, words)
    );
}

#[test]
fn exhaustive_first_word_and_invalid_suffix() {
    let start = Board::startpos();
    let first = Move::quiet(gigachess::Square::new(12), gigachess::Square::new(28)).word();
    for word in 0..=u16::MAX {
        parity(&start, &[word]);
        parity(&start, &[first, word]);
    }
    parity(&start, &[]);
}

#[test]
fn generated_game_prefixes_and_corruption() {
    let mut state = 0x7155_AE19_0462_BD33u64;
    for _ in 0..256 {
        let mut b = Board::startpos();
        let mut words = Vec::new();
        for i in 0..96 {
            let legal = b.legal_moves();
            if legal.is_empty() {
                break;
            }
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let mv = if i % 17 == 0 && b.is_legal(Move::NULL) {
                Move::NULL
            } else {
                legal[state as usize % legal.len()]
            };
            b.play(mv).unwrap();
            words.push(mv.word());
            if i % 11 == 0 {
                parity(&Board::startpos(), &words);
                words.push((state >> 32) as u16);
                parity(&Board::startpos(), &words);
                words.pop();
            }
        }
        parity(&Board::startpos(), &words);
    }
}

#[test]
fn all_960_starting_arrangements() {
    use gigachess::{fen::parse_fen_with_variant, Variant};
    let mut count = 0;
    for light in [0, 2, 4, 6] {
        for dark in [1, 3, 5, 7] {
            for queen in (0..8).filter(|&i| i != light && i != dark) {
                let free: Vec<_> = (0..8)
                    .filter(|&i| i != light && i != dark && i != queen)
                    .collect();
                for a in 0..free.len() {
                    for b in a + 1..free.len() {
                        let mut rank = [b' '; 8];
                        rank[light] = b'B';
                        rank[dark] = b'B';
                        rank[queen] = b'Q';
                        rank[free[a]] = b'N';
                        rank[free[b]] = b'N';
                        let rest: Vec<_> = (0..8).filter(|&i| rank[i] == b' ').collect();
                        rank[rest[0]] = b'R';
                        rank[rest[1]] = b'K';
                        rank[rest[2]] = b'R';
                        let white = std::str::from_utf8(&rank).unwrap();
                        let black = white.to_ascii_lowercase();
                        let fen = format!("{black}/pppppppp/8/8/8/8/PPPPPPPP/{white} w KQkq - 0 1");
                        let start = parse_fen_with_variant(&fen, Variant::Chess960).unwrap();
                        let mut board = start;
                        let mut words = Vec::new();
                        for ply in 0..24 {
                            let legal = board.legal_moves();
                            if legal.is_empty() {
                                break;
                            }
                            let mv = legal[(count * 13 + ply * 17) % legal.len()];
                            board.play(mv).unwrap();
                            words.push(mv.word());
                        }
                        parity(&start, &words);
                        words.push(0x5000);
                        parity(&start, &words);
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 960);
}

#[test]
fn exceptional_transitions_and_checking_null() {
    use gigachess::{fen::parse_fen_with_variant, Variant};
    for (fen, variant) in [
        ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", Variant::Standard),
        ("4k3/8/8/8/8/8/8/5KR1 w G - 0 1", Variant::Chess960),
        ("4k3/8/8/8/8/8/8/6KR w H - 0 1", Variant::Chess960),
        ("4k3/8/8/8/8/8/8/4KR2 w F - 0 1", Variant::Chess960),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", Variant::Standard),
        ("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", Variant::Standard),
        ("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1", Variant::Standard),
    ] {
        let start = parse_fen_with_variant(fen, variant).unwrap();
        parity(&start, &[Move::NULL.word()]);
        for mv in start.legal_moves() {
            parity(&start, &[mv.word()]);
            parity(&start, &[mv.word(), Move::NULL.word()]);
            let mut after = start;
            after.play(mv).unwrap();
            for second in after.legal_moves() {
                parity(&start, &[mv.word(), second.word()]);
            }
        }
    }
}
