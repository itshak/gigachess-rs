use gigachess::{Board, database::position_stats};
use std::{hint::black_box, time::Instant};

fn main() {
    // Mix opening prefixes, an empty game and a truncated illegal stream.
    let book: [&[u16]; 4] = [&[12 | (28<<6),52 | (36<<6),6 | (21<<6)], &[11 | (27<<6)], &[], &[6 | (21<<6), 0]];
    let games: Vec<_> = (0..1_000_000).map(|i| book[i%book.len()]).collect();
    let fen = Board::startpos().to_fen();
    for phase in ["first", "warm"] {
        let t = Instant::now();
        let stats = position_stats(black_box(&fen), black_box(&games));
        let ns = t.elapsed().as_nanos();
        let mut result: Vec<_> = stats.iter().map(|(key, s)| (*key,s.count,s.sample_game,s.sample_ply)).collect();
        result.sort_unstable();
        println!("{phase}\t{ns}\t{result:?}");
    }
}
