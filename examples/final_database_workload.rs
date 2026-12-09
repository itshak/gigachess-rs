// SPDX-License-Identifier: MIT
//! Identical source for prior and recovered 0.5 candidates.
use gigachess::{database, Board};
use std::{hint::black_box, time::Instant};

fn main() {
    let start = Board::startpos().to_fen();
    let mut games = Vec::new();
    for line in include_str!("../tests/data/lichess-2013-01-first300.uci").lines() {
        let mut board = Board::startpos();
        let mut words = Vec::new();
        for token in line.split_ascii_whitespace() {
            let mv = *board
                .legal_moves()
                .iter()
                .find(|m| {
                    let s = m.to_string();
                    let u = if board.king_square(board.turn()) == m.from() {
                        match s.as_str() {
                            "e1h1" => "e1g1",
                            "e1a1" => "e1c1",
                            "e8h8" => "e8g8",
                            "e8a8" => "e8c8",
                            other => other,
                        }
                    } else {
                        s.as_str()
                    };
                    u == token
                })
                .unwrap();
            board.play(mv).unwrap();
            words.push(mv.word());
        }
        let bytes: Vec<_> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let text = database::moves2_to_san_movetext(&start, &bytes, "*").unwrap();
        let expected = database::replay_moves2_hashes(&start, &words).unwrap();
        assert_eq!(
            database::replay_movetext_hashes(&start, &text).unwrap(),
            expected
        );
        assert_eq!(
            database::parse_movetext_to_moves2(&start, &text).unwrap(),
            bytes
        );
        games.push((text, words));
    }
    if std::env::args().nth(1).as_deref() == Some("exact") {
        for (text, words) in &games {
            println!("game {text}");
            for (hash, ply) in database::replay_movetext_hashes(&start, text).unwrap() {
                println!("{hash:016x} {ply}");
            }
            for word in words {
                print!("{word:04x},");
            }
            println!();
        }
        let refs: Vec<&[u16]> = games
            .iter()
            .cycle()
            .take(3000)
            .map(|(_, w)| w.as_slice())
            .collect();
        let mut rows: Vec<_> = database::position_stats(&start, &refs)
            .into_iter()
            .collect();
        rows.sort_unstable_by_key(|(key, _)| *key);
        for (key, stat) in rows {
            println!(
                "stats {key:016x} {} {:?} {}",
                stat.count,
                stat.sample_game(),
                stat.sample_ply
            );
        }
        return;
    }
    let mut checksum = 0u64;
    let t = Instant::now();
    for _ in 0..10 {
        for (text, _) in &games {
            let hashes =
                database::replay_movetext_hashes(black_box(&start), black_box(text)).unwrap();
            for (hash, ply) in &hashes {
                checksum = checksum.rotate_left(1) ^ hash ^ (*ply as u64);
            }
            black_box(hashes);
        }
    }
    println!("hash-movetext\t{}\t{checksum:016x}", t.elapsed().as_nanos());
    let mut checksum = 0u64;
    let t = Instant::now();
    for _ in 0..10 {
        for (text, _) in &games {
            let bytes =
                database::parse_movetext_to_moves2(black_box(&start), black_box(text)).unwrap();
            for b in &bytes {
                checksum = checksum.rotate_left(1) ^ u64::from(*b);
            }
            black_box(bytes);
        }
    }
    println!(
        "parse-movetext\t{}\t{checksum:016x}",
        t.elapsed().as_nanos()
    );
    let mut checksum = 0u64;
    let t = Instant::now();
    for _ in 0..10 {
        for (_, words) in &games {
            let hashes =
                database::replay_moves2_hashes(black_box(&start), black_box(words)).unwrap();
            for (hash, ply) in &hashes {
                checksum = checksum.rotate_left(1) ^ hash ^ (*ply as u64);
            }
            black_box(hashes);
        }
    }
    println!(
        "checked-binary-hashes\t{}\t{checksum:016x}",
        t.elapsed().as_nanos()
    );
    let refs: Vec<&[u16]> = games
        .iter()
        .cycle()
        .take(3000)
        .map(|(_, w)| w.as_slice())
        .collect();
    let t = Instant::now();
    let map = database::position_stats(black_box(&start), black_box(&refs));
    let elapsed = t.elapsed().as_nanos();
    let count: u64 = map.values().map(|s| s.count).sum();
    println!("position-stats\t{elapsed}\t{}:{count}", map.len());
    black_box(map);
}
