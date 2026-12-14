// SPDX-License-Identifier: MIT
//! Diagnostic adapter only: immutable verified snapshot, exact record/start/word
//! identity matched to borrowed certificates. No production API or admission.
use gigachess::{Board, Move, move_event::{MoveAction,MoveEvent}, replay::{Flow,research::CertifiedMoves}};
use plybyte::{Cancel, GameId, NativeDatabase, Start};
use std::{hint::black_box,io::{self,BufRead,Write},time::Instant};
fn byte(h:&mut u64,b:u8){*h=(*h^u64::from(b)).wrapping_mul(1099511628211);}
fn num(h:&mut u64,n:u64){for b in n.to_le_bytes(){byte(h,b);}}
fn event_move(e:MoveEvent)->Move{match e.action{MoveAction::Piece{from,to,castle_rook:Some(_),..}=>Move::quiet(from,to),_=>e.encoded}}
fn token(h:&mut u64,m:Move){let mut b=[0u8;5];b[..2].copy_from_slice(&m.from().to_alg());b[2..4].copy_from_slice(&m.to().to_alg());
let n=if m.is_null(){b[..4].copy_from_slice(b"0000");4}else if let Some(p)=m.promotion(){b[4]=p.char_upper().to_ascii_lowercase() as u8;5}else{4};
byte(h,b'M');num(h,n as u64);for &x in &b[..n]{byte(h,x);}}
fn main(){
 let path=std::env::args().nth(1).unwrap(); let t=Instant::now();
 let db=NativeDatabase::open_read_only(std::path::Path::new(&path),Default::default()).unwrap();
 let open=t.elapsed().as_nanos();let c=Cancel::default();
 let t=Instant::now();
 let (id,words)=db.read(&c,|s|{assert_eq!(s.verify()? as u64,s.count()?);let mut w=Vec::new();for i in 0..s.count()?{let v=s.mainline(GameId(i+1))?;assert_eq!(v.start(),&Start::Standard);w.push(v.moves().collect::<Vec<_>>());}Ok((s.id(),w))}).unwrap();
 let verified=t.elapsed().as_nanos();let t=Instant::now();
 let start=Board::startpos();let cert:Vec<_>=words.iter().map(|w|CertifiedMoves::certify(&start,w,false).unwrap()).collect();
 eprintln!("open_ns={open} verify_and_copy_ns={verified} certification_ns={} games={} moves={}",t.elapsed().as_nanos(),words.len(),words.iter().map(Vec::len).sum::<usize>());
 for line in io::stdin().lock().lines(){let mode=line.unwrap();let t=Instant::now();let (count,moves,h)=db.read(&c,|s|{
  assert_eq!(s.id(),id);let count=s.count()?;assert_eq!(count as usize,cert.len());let mut h=14695981039346656037;let mut moves=0;
  for i in 0..count {let v=s.mainline(GameId(i+1))?;assert_eq!(v.start(),&Start::Standard);byte(&mut h,b'G');num(&mut h,i);
    if mode=="direct" {let mut b=start;for w in v.moves(){let m=Move::from_word(w);let e=MoveEvent::from_validated(&b,m).unwrap();b.make_move_fast(m);token(&mut h,event_move(e));moves+=1;}black_box(b);}
    else {let idx=i as usize;assert!(v.moves().eq(words[idx].iter().copied()));let callback=|_:&Board,e:MoveEvent,_:usize|{token(&mut h,event_move(e));moves+=1;Flow::Continue};let b=match mode.as_str(){"reference"=>cert[idx].replay_fast_events_reference(callback),"fused"=>cert[idx].replay_fast_events(callback),_=>panic!("unknown mode")};black_box(b);}
    byte(&mut h,b'Z');
  } Ok((count,moves,h))}).unwrap();
  println!("{{\"mode\":\"{}\",\"scan_ns\":{},\"records\":{},\"moves\":{},\"digest\":\"{:016x}\"}}",mode,t.elapsed().as_nanos(),count,moves,h);io::stdout().flush().unwrap();
 }
}
