// SPDX-License-Identifier: MIT
//! Pinned-snapshot diagnostic. All certificates borrow exact immutable bytes;
//! no proof survives the transaction. The accessor is a temporary CI patch.
use gigachess::{
    move_event::{MoveAction, MoveEvent},
    replay::{
        research::{CertifiedBytes, CertifiedMoves},
        Flow,
    },
    Board, Move,
};
use plybyte::{Cancel, GameId, NativeDatabase, Start};
use std::{
    hint::black_box,
    io::{self, BufRead, Write},
    time::Instant,
};
fn byte(h: &mut u64, b: u8) {
    *h = (*h ^ u64::from(b)).wrapping_mul(1099511628211);
}
fn num(h: &mut u64, n: u64) {
    for b in n.to_le_bytes() {
        byte(h, b);
    }
}
fn projected(e: MoveEvent) -> Move {
    match e.action {
        MoveAction::Piece {
            from,
            to,
            castle_rook: Some(_),
            ..
        } => Move::quiet(from, to),
        _ => e.encoded,
    }
}
fn token(h: &mut u64, m: Move) {
    let mut b = [0u8; 5];
    b[..2].copy_from_slice(&m.from().to_alg());
    b[2..4].copy_from_slice(&m.to().to_alg());
    let n = if m.is_null() {
        b[..4].copy_from_slice(b"0000");
        4
    } else if let Some(p) = m.promotion() {
        b[4] = p.char_upper().to_ascii_lowercase() as u8;
        5
    } else {
        4
    };
    byte(h, b'M');
    num(h, n as u64);
    for &x in &b[..n] {
        byte(h, x);
    }
}
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let t = Instant::now();
    let db =
        NativeDatabase::open_read_only(std::path::Path::new(&path), Default::default()).unwrap();
    let open = t.elapsed().as_nanos();
    let c = Cancel::default();
    db.read(&c,|s|{
 let count=s.count()?;let id=s.id();let t=Instant::now();assert_eq!(s.verify()? as u64,count);
 let verify=t.elapsed().as_nanos();
 let t=Instant::now();let mut views=Vec::with_capacity(count as usize);
 for i in 0..count{let v=s.mainline(GameId(i+1))?;assert_eq!(v.start(),&Start::Standard);views.push(v);}
 let lookup=t.elapsed().as_nanos();let start=Board::startpos();
 let t=Instant::now();let bytes:Vec<_>=views.iter().map(|v|CertifiedBytes::certify(&start,v.research_words_bytes(),false).unwrap()).collect();
 let byte_cert=t.elapsed().as_nanos();
 let t=Instant::now();let words:Vec<Vec<u16>>=views.iter().map(|v|v.moves().collect()).collect();
 let copy=t.elapsed().as_nanos();
 let t=Instant::now();let cert:Vec<_>=words.iter().map(|w|CertifiedMoves::certify(&start,w,false).unwrap()).collect();
 let word_cert=t.elapsed().as_nanos();
 // Exact event and full state parity for every record; separate setup.
 let t=Instant::now();
 for (i,b) in bytes.iter().enumerate(){
  let mut reference=start;let mut result=b.replay_fast_events_minimal(|post,e,p|{
   let m=Move::from_word(words[i][p-1]);assert_eq!(e,MoveEvent::from_validated(&reference,m).unwrap());reference.play(m).unwrap();assert_eq!(post.to_fen(),reference.to_fen());Flow::Continue
  });result.refresh_caches().unwrap();assert_eq!(result.to_board96().unwrap(),reference.to_board96().unwrap());
 }
 eprintln!("open_ns={open} verify_ns={verify} lookup_ns={lookup} byte_cert_ns={byte_cert} copy_ns={copy} word_cert_ns={word_cert} parity_ns={} games={count} moves={}",t.elapsed().as_nanos(),words.iter().map(Vec::len).sum::<usize>());
 for line in io::stdin().lock().lines(){let mode=line.unwrap();let t=Instant::now();assert_eq!(s.id(),id);let mut h=14695981039346656037;let mut moves=0;
 for i in 0..count{let j=i as usize;let fetched;
  let v=if mode=="prepared-minimal"{&views[j]}else{fetched=s.mainline(GameId(i+1))?;&fetched};
  assert_eq!(v.start(),&Start::Standard);byte(&mut h,b'G');num(&mut h,i);
  let callback=|_:&Board,e:MoveEvent,_:usize|{token(&mut h,projected(e));moves+=1;Flow::Continue};
  let b=match mode.as_str(){
   "copied"=>{assert!(v.moves().eq(words[j].iter().copied()));cert[j].replay_fast_events(callback)},
   "borrowed-reference"=>{assert!(bytes[j].is_same_borrow(v.research_words_bytes()));bytes[j].replay_fast_events_reference(callback)},
   "borrowed-fused"=>{assert!(bytes[j].is_same_borrow(v.research_words_bytes()));bytes[j].replay_fast_events(callback)},
   "borrowed-minimal"|"prepared-minimal"=>{assert!(bytes[j].is_same_borrow(v.research_words_bytes()));bytes[j].replay_fast_events_minimal(callback)},
   _=>panic!("unknown mode")
  };
  black_box(b);byte(&mut h,b'Z');
 }
 println!("{{\"mode\":\"{}\",\"scan_ns\":{},\"records\":{},\"moves\":{},\"digest\":\"{:016x}\"}}",mode,t.elapsed().as_nanos(),count,moves,h);io::stdout().flush().unwrap();
 }
 Ok(())
 }).unwrap();
}
