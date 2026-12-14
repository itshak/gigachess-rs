// SPDX-License-Identifier: MIT
//! Pinned-snapshot diagnostic. All certificates borrow exact immutable bytes;
//! no proof survives the transaction. The accessor is a temporary CI patch.
use gigachess::{
    move_event::{MoveAction, MoveEvent},
    replay::{
        research::{SharedStartCertifiedBytes, ValidatedReplayStart},
        Flow,
    },
    Board, Move,
};
use plybyte::{Cancel, GameId, NativeDatabase, NativeOptions, Start};
use std::{
    hint::black_box,
    io::{self, BufRead, Write},
    time::{Duration, Instant},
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
    // Read-only, isolated immutable benchmark database. Hold one snapshot
    // for setup + 30 paired blocks; preserve normal cancellation checks.
    // Production NativeOptions defaults and driver code remain untouched.
    let options = NativeOptions {
        max_read_age: Duration::from_secs(1800),
        ..Default::default()
    };
    eprintln!(
        "benchmark_read_age_seconds={}",
        options.max_read_age.as_secs()
    );
    let db = NativeDatabase::open_read_only(std::path::Path::new(&path), options).unwrap();
    let c = Cancel::default();
    db.read(&c, |s| {
        let count=s.count()?;let sid=s.id();
        let t=Instant::now();assert_eq!(s.verify()? as u64,count);let verify=t.elapsed().as_nanos();
        let start=Board::startpos();
        let t=Instant::now();let mut views=Vec::with_capacity(count as usize);
        for i in 0..count {let v=s.mainline(GameId(i+1))?;assert_eq!(v.start(),&Start::Standard);views.push(v);}
        let point_setup=t.elapsed().as_nanos();
        let t=Instant::now();let mut cursor_count=0;
        s.research_visit_mainlines(|id,v| {
            assert_eq!(id,GameId(cursor_count+1));
            assert_eq!(v.start(),views[cursor_count as usize].start());
            assert!(core::ptr::eq(v.research_words_bytes(),views[cursor_count as usize].research_words_bytes()));
            cursor_count+=1;Ok(())
        })?;
        assert_eq!(cursor_count,count);let cursor_setup=t.elapsed().as_nanos();
        let t=Instant::now();let proof=ValidatedReplayStart::new(&start).unwrap();
        let shared:Vec<_>=views.iter().map(|v|proof.certify_fast(v.research_words_bytes(),false).unwrap()).collect();
        let shared_setup=t.elapsed().as_nanos();
        let t=Instant::now();
        for (i,v) in views.iter().enumerate() {
            let mut reference=start;let mut words=v.moves();
            let mut actual=shared[i].replay_fast_events_planes(|post,e,_|{
                let m=Move::from_word(words.next().unwrap());
                assert_eq!(e,MoveEvent::from_validated(&reference,m).unwrap());
                reference.play(m).unwrap();assert_eq!(post.to_fen(),reference.to_fen());Flow::Continue
            });
            assert!(words.next().is_none());
            actual.refresh_caches().unwrap();assert_eq!(actual.to_board96().unwrap(),reference.to_board96().unwrap());
        }
        eprintln!("verify_ns={verify} point_setup_ns={point_setup} cursor_setup_ns={cursor_setup} shared_cert_ns={shared_setup} parity_ns={} games={count} moves={} shared_token_bytes={} shared_capacity={}",t.elapsed().as_nanos(),views.iter().map(|v|v.len()).sum::<usize>(),std::mem::size_of::<SharedStartCertifiedBytes<'_>>(),shared.capacity());
        for line in io::stdin().lock().lines() {
            let mode=line.unwrap();assert_eq!(s.id(),sid);let t=Instant::now();
            let mut h=14695981039346656037;let mut moves=0;let mut seen=0u64;
            let mut consume=|id:GameId, v_start: &Start, v_bytes: &[u8]| {
                assert_eq!(id,GameId(seen+1));assert_eq!(v_start,&Start::Standard);
                let j=seen as usize;byte(&mut h,b'G');num(&mut h,seen);
                let callback=|_:&Board,e:MoveEvent,_:usize| {token(&mut h,projected(e));moves+=1;Flow::Continue};
                assert!(shared[j].is_same_borrow(&start,v_bytes));
                let b=if mode=="cursor-planes"||mode=="prepared-planes" {
                    shared[j].replay_fast_events_planes(callback)
                } else {
                    shared[j].replay_fast_events_minimal(callback)
                };
                black_box(b);byte(&mut h,b'Z');seen+=1;
            };
            if mode=="cursor-chain"||mode=="cursor-planes" {
                s.research_visit_mainlines(|id,v| {consume(id,v.start(),v.research_words_bytes());Ok(())})?;
            } else if mode=="prepared-planes" {
                for (i,v) in views.iter().enumerate(){consume(GameId(i as u64+1),v.start(),v.research_words_bytes())}
            } else {
                assert!(mode=="point-chain");
                for i in 0..count {let id=GameId(i+1);let v=s.mainline(id)?;consume(id,v.start(),v.research_words_bytes());}
            }
            assert_eq!(seen,count);
            println!(r#"{{"mode":"{}","scan_ns":{},"records":{},"moves":{},"digest":"{:016x}"}}"#,mode,t.elapsed().as_nanos(),seen,moves,h);
            io::stdout().flush().unwrap();
        }
        Ok(())
    }).unwrap();
}
