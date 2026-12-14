// SPDX-License-Identifier: MIT
//! Independent Shakmaty legal replay, standard UCI sink. No GigaChess state
//! transition or move decoding used by this oracle.
use shakmaty::{san::SanPlus, uci::UciMove, CastlingMode, Chess};
use std::io::{BufReader, BufWriter, Read, Write};
fn byte(h: &mut u64, b: u8) {
    *h = (*h ^ u64::from(b)).wrapping_mul(1099511628211);
}
fn number(h: &mut u64, n: u64) {
    for b in n.to_le_bytes() {
        byte(h, b);
    }
}
fn main() {
    let mut src = BufReader::new(std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap());
    let mut dst = BufWriter::new(std::fs::File::create(std::env::args().nth(2).unwrap()).unwrap());
    let mut h = 14695981039346656037u64;
    let mut games = 0u64;
    let mut plies = 0u64;
    let mut n = [0u8; 4];
    let mut buf = Vec::new();
    loop {
        if src.read(&mut n[..1]).unwrap() == 0 {
            break;
        }
        src.read_exact(&mut n[1..]).unwrap();
        let len = u32::from_le_bytes(n) as usize;
        assert!(len > 0);
        buf.resize(len * 2, 0);
        src.read_exact(&mut buf).unwrap();
        byte(&mut h, b'G');
        number(&mut h, games);
        writeln!(dst,"[Event \"Replay projection\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n").unwrap();
        let mut pos = Chess::default();
        for (ply, b) in buf.chunks_exact(2).enumerate() {
            let w = u16::from_le_bytes([b[0], b[1]]);
            let from = w & 63;
            let to = (w >> 6) & 63;
            let promotion = w >> 12;
            assert!(promotion <= 4);
            let mut uci = [
                b'a' + (from % 8) as u8,
                b'1' + (from / 8) as u8,
                b'a' + (to % 8) as u8,
                b'1' + (to / 8) as u8,
                b' ',
            ];
            let len = if promotion == 0 {
                4
            } else {
                uci[4] = b" nbrq"[promotion as usize];
                5
            };
            let m = std::str::from_utf8(&uci[..len])
                .unwrap()
                .parse::<UciMove>()
                .unwrap()
                .to_move(&pos)
                .unwrap_or_else(|e| panic!("game {games} ply {plies}: {e:?}"));
            let projected = UciMove::from_move(m, CastlingMode::Standard).to_string();
            byte(&mut h, b'M');
            number(&mut h, projected.len() as u64);
            for b in projected.bytes() {
                byte(&mut h, b);
            }
            if ply % 2 == 0 {
                write!(dst, "{}. ", ply / 2 + 1).unwrap();
            }
            let san = SanPlus::from_move_and_play_unchecked(&mut pos, m);
            write!(dst, "{san} ").unwrap();
            if ply % 12 == 11 {
                writeln!(dst).unwrap();
            }
            plies += 1;
        }
        writeln!(dst, "*\n").unwrap();
        byte(&mut h, b'Z');
        games += 1;
    }
    dst.flush().unwrap();
    println!("{{\"games\":{games},\"plies\":{plies},\"digest\":\"{h:016x}\"}}");
}
