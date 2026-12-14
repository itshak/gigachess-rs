// SPDX-License-Identifier: MIT
//! Research-only same-sink replay screen. Corpus generated independently.
use gigachess::{move_event::{MoveAction, MoveEvent}, Board, Move};
use std::{hint::black_box, io::{self, BufRead, Write}, time::Instant};

fn byte(h: &mut u64, b: u8) { *h = (*h ^ u64::from(b)).wrapping_mul(1099511628211); }
fn number(h: &mut u64, n: u64) { for b in n.to_le_bytes() { byte(h,b); } }
fn token(h: &mut u64, m: Move, event: MoveEvent) {
    let m = match event.action {
        MoveAction::Piece { from, to, castle_rook: Some(_), .. } => Move::quiet(from,to),
        _ => m,
    };
    let mut buf = [0u8;5];
    buf[..2].copy_from_slice(&m.from().to_alg());
    buf[2..4].copy_from_slice(&m.to().to_alg());
    let n = if m.is_null() { buf[..4].copy_from_slice(b"0000"); 4 }
        else if let Some(p) = m.promotion() { buf[4]=p.char_upper().to_ascii_lowercase() as u8; 5 }
        else { 4 };
    byte(h,b'M'); number(h,n as u64);
    for &b in &buf[..n] { byte(h,b); }
}
fn sample(games: &[Vec<u16>], mode: &str) -> (u128,u64) {
    let start = Board::startpos();
    let t = Instant::now();
    let mut h=14695981039346656037u64;
    for (i,game) in black_box(games).iter().enumerate() {
        byte(&mut h,b'G'); number(&mut h,i as u64);
        let mut board = start;
        for &w in game {
            let m=Move::from_word(w);
            if mode.ends_with("-event") {
                let event=MoveEvent::from_validated(&board,m).unwrap();
                token(&mut h,m,event);
            } else {
                for b in w.to_le_bytes() { byte(&mut h,b); }
            }
            match mode.trim_end_matches("-event") {
                "raw" => {},
                "checked-fast" => { board.play_fast(m).unwrap(); },
                "checked-full" => { board.play(m).unwrap(); },
                "trusted-fast" => { board.make_move_fast(m); },
                "trusted-full" => { board.make_move_unchecked(m); },
                "trusted-hashed" => { board.make_move_hashed(m); },
                "trusted-checkered" => { board.make_move_checkered(m); },
                "validate-fast" => { assert!(board.is_legal(m)); board.make_move_fast(m); },
                _ => panic!("unknown mode {mode}"),
            }
        }
        if mode != "raw" { black_box(board); }
        byte(&mut h,b'Z');
    }
    (t.elapsed().as_nanos(),h)
}
fn main() {
    let file=std::env::args().nth(1).unwrap();
    let input=std::fs::read(file).unwrap();
    let mut games=Vec::new();
    let mut rest=input.as_slice();
    while !rest.is_empty() {
        let n=u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        rest=&rest[4..];
        assert!(n>0 && rest.len()>=n*2);
        games.push(rest[..n*2].chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect::<Vec<_>>());
        rest=&rest[n*2..];
    }
    let t=Instant::now();
    for game in &games {
        let mut reference=Board::startpos();
        let mut checked_fast=reference;
        let mut trusted_fast=reference;
        let mut trusted_full=reference;
        for &w in game {
            let m=Move::from_word(w);
            assert_eq!(MoveEvent::legal(&reference,m),MoveEvent::from_validated(&reference,m));
            reference.play(m).unwrap();
            checked_fast.play_fast(m).unwrap();
            trusted_fast.make_move_fast(m);
            trusted_full.make_move_unchecked(m);
            let fen=reference.to_fen();
            assert_eq!(checked_fast.to_fen(),fen);
            assert_eq!(trusted_fast.to_fen(),fen);
            assert_eq!(trusted_full.to_board96().unwrap(),reference.to_board96().unwrap());
        }
    }
    eprintln!("certification_and_parity_ns={} games={} plies={}",t.elapsed().as_nanos(),games.len(),games.iter().map(Vec::len).sum::<usize>());
    for line in io::stdin().lock().lines() {
        let mode=line.unwrap();
        let (ns,digest)=sample(&games,&mode);
        println!("{mode}\t{ns}\t{digest:016x}");
        io::stdout().flush().unwrap();
    }
}
