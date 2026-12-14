// SPDX-License-Identifier: MIT
// First-party deterministic corpus and equivalent hash-only replay probe.
use gigachess::{replay::replay_moves2_stream_from, Board};
use std::{
    fs,
    hint::black_box,
    io::{BufWriter, Write},
    time::Instant,
};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args[1] == "generate" {
        let count: usize = args[3].parse().unwrap();
        let mut out = BufWriter::new(fs::File::create(&args[2]).unwrap());
        let mut rng = 0xA927_660F_91C3_97D1u64;
        for _ in 0..count {
            let mut b = Board::startpos();
            let mut words = Vec::with_capacity(80);
            for _ in 0..80 {
                let legal = b.legal_moves();
                if legal.is_empty() {
                    break;
                }
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let mv = legal[(rng % legal.len() as u64) as usize];
                b.play(mv).unwrap();
                words.push(mv.word());
            }
            out.write_all(&(words.len() as u16).to_le_bytes()).unwrap();
            for w in words {
                out.write_all(&w.to_le_bytes()).unwrap();
            }
        }
        out.flush().unwrap();
        return;
    }
    assert_eq!(args[1], "bench");
    let bytes = fs::read(&args[2]).unwrap();
    assert_eq!(bytes.len() % 2, 0);
    let words: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    let mut games = Vec::new();
    let mut off = 0;
    let mut plies = 0;
    while off < words.len() {
        let n = words[off] as usize;
        off += 1;
        games.push(&words[off..off + n]);
        plies += n;
        off += n;
    }
    let start = Board::startpos();
    let mut results = Vec::with_capacity(games.len());
    let now = Instant::now();
    for g in black_box(&games) {
        results.push(replay_moves2_stream_from(&start, g));
    }
    let elapsed = now.elapsed().as_nanos();
    let mut out = BufWriter::new(fs::File::create(&args[3]).unwrap());
    for (g, result) in games.iter().zip(results) {
        assert_eq!(result.moves_played, g.len());
        out.write_all(&result.hash.expect("legal corpus").to_le_bytes())
            .unwrap();
    }
    out.flush().unwrap();
    println!("{},{},{}", games.len(), plies, elapsed);
}
