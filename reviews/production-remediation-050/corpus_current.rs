use gigachess::{Board, database::position_stats};
use std::{env, fs, time::Instant};

fn main() {
    let op = env::args().nth(1).unwrap();
    if op == "prepare" {
        let mut text = String::new();
        for line in include_str!("../tests/data/lichess-2013-01-first300.uci").lines() {
            let mut b = Board::startpos();
            for token in line.split_ascii_whitespace() {
                let m = *b.legal_moves().iter().find(|m| {
                    let s=m.to_string();
                    let u = if b.king_square(b.turn()) == m.from() {
                        match s.as_str() {"e1h1"=>"e1g1","e1a1"=>"e1c1","e8h8"=>"e8g8","e8a8"=>"e8c8", other=>other}
                    } else { s.as_str() };
                    u==token
                }).unwrap();
                b.play(m).unwrap();
                text.push_str(&format!("{} ",m.word()));
            }
            text.push('\n');
        }
        fs::write("words.txt",text).unwrap();
        return;
    }
    let text=fs::read_to_string("words.txt").unwrap();
    let games:Vec<Vec<u16>>=text.lines().map(|l| l.split_ascii_whitespace().map(|s|s.parse().unwrap()).collect()).collect();
    let refs:Vec<&[u16]>=games.iter().cycle().take(3000).map(Vec::as_slice).collect();
    let start=Board::startpos().to_fen();
    for _ in 0..2 {
        let now=Instant::now();
        let map=position_stats(&start,&refs);
        let ns=now.elapsed().as_nanos();
        if op=="exact" {
            let mut entries:Vec<_>=map.into_iter().collect();
            entries.sort_unstable_by_key(|e|e.0);
            for (h,s) in entries {println!("{h} {} {:?} {}",s.count,s.sample_game(),s.sample_ply);}
            return;
        }
        println!("{ns} {}",std::hint::black_box(map).len());
    }
}
