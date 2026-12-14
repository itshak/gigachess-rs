// SPDX-License-Identifier: MIT
// Reviewer/operator-only four-arm benchmark. Not part of source handoff.
use gigachess::{Board, Color, Role, Move, Flow, Variant, fen::parse_fen_with_variant,
    move_event::{MoveEvent, MoveAction}};
#[cfg(feature="replay-research")]
use gigachess::replay::research as api;
#[cfg(feature="replay-foundation")]
use gigachess::replay::foundation as api;
use std::{hint::black_box, io::{self,BufRead,Write}, time::Instant, sync::atomic::{AtomicBool,Ordering}};
struct Record { start: usize, data: Vec<u8> }
struct Corpus { starts: Vec<Board>, records: Vec<Record>, oracle: Option<Vec<Vec<Board>>> }
fn load(path:&str)->Corpus {
    if path.ends_with(".tsv") {
        let text=std::fs::read_to_string(path).unwrap();
        let mut starts=Vec::new();let mut records=Vec::new();let mut expected=Vec::new();
        let mut variant=Variant::Standard;
        for line in text.lines() {
            let mut fields=line.splitn(3,'\t');
            let tag=fields.next().unwrap(); let arg=fields.next().unwrap(); let fen=fields.next().unwrap();
            if tag=="G" {
                variant=if arg=="1"{Variant::Chess960}else{Variant::Standard};
                starts.push(parse_fen_with_variant(fen,variant).unwrap());
                records.push(Record{start:starts.len()-1,data:Vec::new()});
                expected.push(Vec::new());
            } else {
                assert_eq!(tag,"M");
                records.last_mut().unwrap().data.extend_from_slice(&arg.parse::<u16>().unwrap().to_le_bytes());
                expected.last_mut().unwrap().push(parse_fen_with_variant(fen,variant).unwrap());
            }
        }
        Corpus{starts,records,oracle:Some(expected)}
    } else {
        let bytes=std::fs::read(path).unwrap();
        let mut rest=bytes.as_slice(); let mut records=Vec::new();
        while !rest.is_empty() {
            let n=u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            rest=&rest[4..]; assert!(n>0 && n*2<=rest.len());
            records.push(Record{start:0,data:rest[..n*2].to_vec()});rest=&rest[n*2..];
        }
        Corpus{starts:vec![Board::startpos()],records,oracle:None}
    }
}
fn words(data:&[u8])->impl Iterator<Item=Move>+'_ {
    data.chunks_exact(2).map(|b|Move::from_word(u16::from_le_bytes([b[0],b[1]])))
}
fn coherent(mut b:Board)->[u8;96] { b.refresh_caches().unwrap();b.to_board96().unwrap() }
fn logical(b:&Board,other:&Board) {
    for c in [Color::White,Color::Black] {
        for r in [Role::Pawn,Role::Knight,Role::Bishop,Role::Rook,Role::Queen,Role::King] {
            assert_eq!(b.piece_bb(c,r),other.piece_bb(c,r));
        }
    }
    assert_eq!(b.turn(),other.turn());assert_eq!(b.castling_rights(),other.castling_rights());
    for i in 0..4 {if b.castling_rights() & (1<<i)!=0 {assert_eq!(b.castling_rook_square(i),other.castling_rook_square(i));}}
    assert_eq!(b.en_passant(),other.en_passant());assert_eq!(b.halfmove_clock(),other.halfmove_clock());
    assert_eq!(b.fullmove_number(),other.fullmove_number());assert_eq!(b.variant(),other.variant());
}
fn mix(h:&mut u64,v:u64){*h=h.rotate_left(7)^v.wrapping_mul(0x9e3779b185ebca87);}
fn event(h:&mut u64,e:MoveEvent) {
    mix(h,e.encoded.word() as u64);mix(h,e.side as u64);
    match e.action {
        MoveAction::Null=>mix(h,1),
        MoveAction::Piece{mover,from,to,resulting_role,captured,castle_rook}=>{
            mix(h,2);mix(h,mover.code() as u64);mix(h,from.index() as u64);
            mix(h,to.index() as u64);mix(h,resulting_role as u64);
            if let Some(c)=captured{mix(h,1);mix(h,c.square.index() as u64);mix(h,c.piece.code() as u64);}else{mix(h,0);}
            if let Some(r)=castle_rook{mix(h,1);mix(h,r.from.index() as u64);mix(h,r.to.index() as u64);}else{mix(h,0);}
        }
    }
}
fn pos(h:&mut u64,b:&Board,p:usize) {
    mix(h,b.piece_bb(Color::White,Role::Bishop));mix(h,b.piece_bb(Color::Black,Role::Queen));mix(h,p as u64);
}
#[cfg(not(any(feature="replay-foundation",feature="replay-research")))]
struct Token<'a>{start:&'a Board,data:&'a[u8]}
#[cfg(any(feature="replay-foundation",feature="replay-research"))]
type Token<'a>=api::SharedStartCertifiedBytes<'a>;
#[cfg(any(feature="replay-foundation",feature="replay-research"))]
type Start<'a>=api::ValidatedReplayStart<'a>;
#[cfg(not(any(feature="replay-foundation",feature="replay-research")))]
type Start<'a>=&'a Board;
fn proof(b:&Board)->Start<'_> {
    #[cfg(any(feature="replay-foundation",feature="replay-research"))] {api::ValidatedReplayStart::new(b).unwrap()}
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {b.to_board96().unwrap();b}
}
#[cfg(not(any(feature="replay-foundation",feature="replay-research")))]
fn admission<'a>(start:&'a Board,data:&'a[u8],fast:bool,check_start:bool)->Token<'a>{
    assert_eq!(data.len()%2,0);if check_start{start.to_board96().unwrap();}
    let mut b=*start;
    for m in words(data) {
        if fast {
            assert!(m.is_null()||m.to()!=b.king_square(b.turn().other()));
            b.play_fast(m).unwrap();
        } else {
            assert!(MoveEvent::from_validated(&b,m).is_some());
            b.play(m).unwrap();
        }
    }
    Token{start,data}
}
fn prepare<'a>(c:&'a Corpus,p:&'a[Start<'a>],mode:&str)->Vec<Token<'a>> {
    c.records.iter().map(|r|{
        #[cfg(any(feature="replay-foundation",feature="replay-research"))] {
            match mode {
                "admit-reference"=>api::SharedStartCertifiedBytes::certify(&c.starts[r.start],&r.data,true).unwrap(),
                "admit-fast"=>api::SharedStartCertifiedBytes::certify_fast(&c.starts[r.start],&r.data,true).unwrap(),
                _=>p[r.start].certify_fast(&r.data,true).unwrap(),
            }
        }
        #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
            // For the shared-start workload the baseline adapter uses the
            // already validated immutable start, too. Per-record modes
            // validate the start in every arm.
            if mode=="admit-reference" || mode=="admit-fast" {
                admission(&c.starts[r.start],&r.data,mode!="admit-reference",true)
            } else {
                admission(p[r.start],&r.data,true,false)
            }
        }
    }).collect()
}
fn events<F:FnMut(&Board,MoveEvent,usize)->Flow>(t:&Token<'_>,mut cb:F)->Board{
    #[cfg(feature="replay-research")] {t.replay_fast_events_planes(cb)}
    #[cfg(feature="replay-foundation")] {t.replay_fast_events_reference(cb)}
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        let mut b=*t.start;
        for (i,m) in words(t.data).enumerate(){
            let e=MoveEvent::from_validated(&b,m).unwrap();b.make_move_fast(m);
            if cb(&b,e,i+1)==Flow::Break{break;}
        }b
    }
}
fn positions<F:FnMut(&Board,usize)->Flow>(t:&Token<'_>,mut cb:F)->Board{
    #[cfg(feature="replay-research")] {t.replay_positions_minimal::<true,_>(cb)}
    #[cfg(feature="replay-foundation")] {t.replay_positions_reference(cb)}
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        let mut b=*t.start;if cb(&b,0)==Flow::Break{return b;}
        for (i,m) in words(t.data).enumerate(){b.make_move_fast(m);if cb(&b,i+1)==Flow::Break{break;}}b
    }
}
#[cfg(any(feature="replay-foundation",feature="replay-research"))]
type WordToken<'a>=api::CertifiedMoves<'a>;
#[cfg(not(any(feature="replay-foundation",feature="replay-research")))]
struct WordToken<'a>{start:Board, data:&'a[u16]}
fn decode_words(c:&Corpus)->Vec<Vec<u16>>{
    c.records.iter().map(|r|words(&r.data).map(|m|m.word()).collect()).collect()
}
fn prepare_words<'a>(c:&Corpus,w:&'a[Vec<u16>])->Vec<WordToken<'a>> {
    c.records.iter().zip(w).map(|(r,data)|{
        let start=&c.starts[r.start];
        #[cfg(any(feature="replay-foundation",feature="replay-research"))] {
            api::CertifiedMoves::certify(start,data,true).unwrap()
        }
        #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
            start.to_board96().unwrap();
            let mut b=*start;
            for &word in data{
                let m=Move::from_word(word);
                assert!(MoveEvent::from_validated(&b,m).is_some());b.play(m).unwrap();
            }
            WordToken{start:*start,data}
        }
    }).collect()
}
fn word_events<F:FnMut(&Board,MoveEvent,usize)->Flow>(t:&WordToken<'_>,mut cb:F)->Board{
    #[cfg(feature="replay-research")] {t.replay_fast_events_minimal(cb)}
    #[cfg(feature="replay-foundation")] {t.replay_fast_events_reference(cb)}
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        let mut b=t.start;
        for (i,&word) in t.data.iter().enumerate(){
            let m=Move::from_word(word);
            let e=MoveEvent::from_validated(&b,m).unwrap();b.make_move_fast(m);
            if cb(&b,e,i+1)==Flow::Break{break;}
        }b
    }
}
fn word_full<F:FnMut(&Board,usize)->Flow>(t:&WordToken<'_>,cb:F)->Board{
    #[cfg(any(feature="replay-foundation",feature="replay-research"))] {t.replay_full(cb)}
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        gigachess::replay_moves2_trusted(&t.start,t.data,cb)
    }
}
#[cfg(any(feature="replay-foundation",feature="replay-research"))]
type FullByteToken<'a>=api::CertifiedBytes<'a>;
#[cfg(not(any(feature="replay-foundation",feature="replay-research")))]
struct FullByteToken<'a>{start:Board,data:&'a[u8]}
fn prepare_full_bytes(c:&Corpus)->Vec<FullByteToken<'_>> {
    c.records.iter().map(|r|{
        let start=&c.starts[r.start];
        #[cfg(any(feature="replay-foundation",feature="replay-research"))] {api::CertifiedBytes::certify(start,&r.data,true).unwrap()}
        #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {admission(start,&r.data,false,true);FullByteToken{start:*start,data:&r.data}}
    }).collect()
}
fn byte_full<F:FnMut(&Board,usize)->Flow>(t:&FullByteToken<'_>,mut cb:F)->Board{
    #[cfg(any(feature="replay-foundation",feature="replay-research"))] {t.replay_full(cb)}
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        let mut b=t.start;if cb(&b,0)==Flow::Break{return b;}
        for (i,m) in words(t.data).enumerate(){b.make_move_unchecked(m);if cb(&b,i+1)==Flow::Break{break;}}b
    }
}
#[cfg(not(any(feature="replay-foundation",feature="replay-research")))]
fn baseline_full<F,P>(start:&Board,data:&[u8],mut observe:F,mut poll:P)->Result<(Board,usize),()>
where F:FnMut(&Board,MoveEvent,usize)->Result<Flow,()>,P:FnMut()->Result<(),()>{
    assert_eq!(data.len()%2,0);start.to_board96().unwrap();
    let mut b=*start;let mut observing=true;let mut seen=0;
    for (i,m) in words(data).enumerate(){
        poll()?;
        if observing{
            let e=MoveEvent::from_validated(&b,m).unwrap();b.play_fast(m).unwrap();seen=i+1;
            observing=observe(&b,e,seen)?==Flow::Continue;
        }else{
            assert!(m.is_null()||m.to()!=b.king_square(b.turn().other()));b.play_fast(m).unwrap();
        }
    }
    poll()?;Ok((b,seen))
}
fn canceled(start:&Board,data:&[u8],h:&mut u64)->(u64,u64){
    // Actual cancellation after the first observed move, then a mandatory
    // poll before any further validation (including a terminal poll).
    let flag=AtomicBool::new(false);
    let mut calls=0u64;let mut polls=0u64;
    #[cfg(any(feature="replay-foundation",feature="replay-research"))] {
        let mut cb=|_:&Board,e:MoveEvent,_:usize|{event(h,e);calls+=1;flag.store(true,Ordering::Release);Ok::<_,()>(Flow::Break)};
        let mut poll=||{polls+=1;if flag.load(Ordering::Acquire){Err(())}else{Ok(())}};
        #[cfg(feature="replay-research")]
        let result=api::replay_checked_observe_full::<false,(),_,_>(start,data,true,&mut cb,&mut poll);
        #[cfg(feature="replay-foundation")]
        let result=api::replay_checked_observe_full::<(),_,_>(start,data,true,&mut cb,&mut poll);
        if data.is_empty(){assert!(result.is_ok());}
        else{assert!(matches!(result,Err(api::CheckedObservationError::Consumer(()))));}
    }
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        let result=baseline_full(start,data,|_,e,_|{
            event(h,e);calls+=1;flag.store(true,Ordering::Release);Ok(Flow::Break)
        },||{polls+=1;if flag.load(Ordering::Acquire){Err(())}else{Ok(())}});
        if data.is_empty(){assert!(result.is_ok());}else{assert!(result.is_err());}
    }
    assert_eq!(calls,if data.is_empty(){0}else{1});
    assert_eq!(polls,calls+1);mix(h,polls);
    (calls,calls)
}
fn rss()->(u64,u64){
    let s=std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let get=|key:&str| s.lines().find(|l|l.starts_with(key)).and_then(|l|l.split_whitespace().nth(1)).and_then(|n|n.parse().ok()).unwrap_or(0);
    (get("VmRSS:"),get("VmHWM:"))
}
fn checked<F:FnMut(&Board,MoveEvent,usize)->Flow>(start:&Board,data:&[u8],mut cb:F,whole:bool,cancel:&AtomicBool)->(Board,usize){
    #[cfg(feature="replay-research")] {
        if whole {
            let o=api::replay_checked_observe_full::<false,(),_,_>(start,data,true,|b,e,i|Ok(cb(b,e,i)),||{assert!(!cancel.load(Ordering::Acquire));Ok(())}).unwrap();
            (o.terminal,o.observed_plies)
        } else {api::replay_checked_prefix(start,data,true,cb).unwrap()}
    }
    #[cfg(feature="replay-foundation")] {
        if whole {
            let o=api::replay_checked_observe_full::<(),_,_>(start,data,true,|b,e,i|Ok(cb(b,e,i)),||{assert!(!cancel.load(Ordering::Acquire));Ok(())}).unwrap();
            (o.terminal,o.observed_plies)
        } else {api::replay_checked_prefix(start,data,true,cb).unwrap()}
    }
    #[cfg(not(any(feature="replay-foundation",feature="replay-research")))] {
        if whole{
            baseline_full(start,data,|b,e,i|Ok(cb(b,e,i)),||{assert!(!cancel.load(Ordering::Acquire));Ok(())}).unwrap()
        } else {
            assert_eq!(data.len()%2,0);start.to_board96().unwrap();let mut b=*start;let mut seen=0;
            for (i,m) in words(data).enumerate(){
                let e=MoveEvent::from_validated(&b,m).unwrap();b.play_fast(m).unwrap();seen=i+1;
                if cb(&b,e,seen)==Flow::Break{break;}
            }
            (b,seen)
        }
    }
}
fn audit(c:&Corpus,prepared:&[Token<'_>],word_prepared:&[WordToken<'_>],full_bytes:&[FullByteToken<'_>]){
    let mut total=0usize;let cancel=AtomicBool::new(false);
    for (i,(r,t)) in c.records.iter().zip(prepared).enumerate(){
        let start=&c.starts[r.start];let mut b=*start;
        let mut ws=words(&r.data);
        let terminal=events(t,|post,e,p|{
            let m=ws.next().unwrap();assert_eq!(e,MoveEvent::legal(&b,m).unwrap());b.play(m).unwrap();
            logical(post,&b);
            if let Some(expected)=&c.oracle{logical(post,&expected[i][p-1]);}
            total+=1;Flow::Continue
        });
        assert!(ws.next().is_none());assert_eq!(coherent(terminal),b.to_board96().unwrap());
        let mut wref=*start;let mut ws=words(&r.data);
        let wend=word_events(&word_prepared[i],|post,e,_|{
            let m=ws.next().unwrap();assert_eq!(e,MoveEvent::legal(&wref,m).unwrap());wref.play(m).unwrap();logical(post,&wref);Flow::Continue
        });
        assert!(ws.next().is_none());assert_eq!(coherent(wend),b.to_board96().unwrap());
        let mut full_ref=*start;let mut ws=words(&r.data);
        let end=word_full(&word_prepared[i],|post,p|{
            if p!=0{full_ref.play(ws.next().unwrap()).unwrap();}
            logical(post,&full_ref);assert_eq!(post.zobrist(),full_ref.zobrist());assert_eq!(post.checkers_bb(),full_ref.checkers_bb());Flow::Continue
        });
        assert_eq!(end.to_board96().unwrap(),b.to_board96().unwrap());
        let mut full_ref=*start;let mut ws=words(&r.data);
        let end=byte_full(&full_bytes[i],|post,p|{
            if p!=0{full_ref.play(ws.next().unwrap()).unwrap();}
            logical(post,&full_ref);assert_eq!(post.zobrist(),full_ref.zobrist());assert_eq!(post.checkers_bb(),full_ref.checkers_bb());Flow::Continue
        });
        assert_eq!(end.to_board96().unwrap(),b.to_board96().unwrap());
        let mut ch=0;canceled(start,&r.data,&mut ch);
        let mut reference=*start;let mut ws=words(&r.data);
        let end=positions(t,|post,p|{if p!=0{reference.play(ws.next().unwrap()).unwrap();}logical(post,&reference);Flow::Continue});
        assert_eq!(coherent(end),b.to_board96().unwrap());
        // Validate one-pass and early/full contracts, including exact end.
        let mut ref2=*start;let mut ws=words(&r.data);
        let (end,n)=checked(start,&r.data,|post,e,_|{
            let m=ws.next().unwrap();assert_eq!(e,MoveEvent::legal(&ref2,m).unwrap());ref2.play(m).unwrap();logical(post,&ref2);Flow::Continue
        },true,&cancel);
        assert_eq!(n,r.data.len()/2);assert_eq!(coherent(end),b.to_board96().unwrap());
        let stop=12.min(r.data.len()/2);
        let (end,n)=checked(start,&r.data,|_,_,p|if p==stop{Flow::Break}else{Flow::Continue},true,&cancel);
        assert_eq!(n,stop);assert_eq!(coherent(end),b.to_board96().unwrap());
    }
    eprintln!("audit games={} plies={}",c.records.len(),total);
}
fn run(mode:&str,c:&Corpus,p:&[Start<'_>],warm:&[Token<'_>],word_data:&[Vec<u16>],word_warm:&[WordToken<'_>],full_bytes:&[FullByteToken<'_>])->(u128,u64,u64,u64){
    let now=Instant::now();let mut h=0u64;let mut seen=0u64;let mut validated=0u64;
    let cancel=AtomicBool::new(false);
    if mode=="word-decode" {
        let data=decode_words(c);for w in &data{seen+=w.len() as u64;for &v in w{mix(&mut h,v as u64);}}black_box(data);
    } else if mode=="byte-full-admit" {
        let tokens=prepare_full_bytes(c);black_box(&tokens);
        for r in &c.records{validated+=(r.data.len()/2) as u64;mix(&mut h,r.data.len() as u64);}
    } else if mode=="word-admit" {
        let tokens=prepare_words(c,word_data);black_box(&tokens);
        for r in &c.records{validated+=(r.data.len()/2) as u64;mix(&mut h,r.data.len() as u64);}
    } else if mode.starts_with("word-") || mode=="cold-word-events" || mode=="decode-admit-word-events" || mode=="byte-full-cache" {
        let decoded;
        let owned;
        let tokens=if mode=="cold-word-events" || mode=="decode-admit-word-events" {
            let input=if mode=="decode-admit-word-events"{decoded=decode_words(c);decoded.as_slice()}else{word_data};
            owned=prepare_words(c,input);validated=c.records.iter().map(|r|(r.data.len()/2) as u64).sum();owned.as_slice()
        }else{word_warm};
        for (i,t) in tokens.iter().enumerate(){
            mix(&mut h,i as u64);
            let b=if mode=="word-full-cache" {
                word_full(t,|b,p|{pos(&mut h,b,p);mix(&mut h,b.zobrist());mix(&mut h,b.checkers_bb());seen+=1;Flow::Continue})
            }else if mode=="byte-full-cache" {
                byte_full(&full_bytes[i],|b,p|{pos(&mut h,b,p);mix(&mut h,b.zobrist());mix(&mut h,b.checkers_bb());seen+=1;Flow::Continue})
            }else {
                word_events(t,|_,e,p|{event(&mut h,e);seen+=1;if mode=="word-events-early"&&p>=12{Flow::Break}else{Flow::Continue}})
            };black_box(b);
        }
    } else if mode=="cancel-after-first" {
        for (i,r) in c.records.iter().enumerate(){mix(&mut h,i as u64);let (s,v)=canceled(&c.starts[r.start],&r.data,&mut h);seen+=s;validated+=v;}
    } else if mode.starts_with("admit-"){
        let ts=prepare(c,p,mode);
        black_box(&ts);for r in &c.records{validated+=(r.data.len()/2) as u64;mix(&mut h,r.data.len() as u64);}
    } else if mode=="prepare" {
        let proofs:Vec<_>=c.starts.iter().map(proof).collect();
        let ts=prepare(c,&proofs,"admit-shared");
        black_box(&ts);for r in &c.records{validated+=(r.data.len()/2) as u64;mix(&mut h,r.data.len() as u64);}
    } else if mode.starts_with("checked-") {
        let whole=mode!="checked-prefix-early";let early=mode!="checked-full";
        for (i,r) in c.records.iter().enumerate(){
            mix(&mut h,i as u64);
            let (b,n)=checked(&c.starts[r.start],&r.data,|_,e,p|{event(&mut h,e);seen+=1;if early&&p>=12{Flow::Break}else{Flow::Continue}},whole,&cancel);
            validated+=if whole{(r.data.len()/2) as u64}else{n as u64};black_box(b);
        }
    } else {
        let proofs;
        let owned;
        let tokens=if mode.starts_with("cold-") {
            proofs=c.starts.iter().map(proof).collect::<Vec<_>>();
            owned=prepare(c,&proofs,"admit-shared");validated=c.records.iter().map(|r|(r.data.len()/2) as u64).sum();owned.as_slice()
        }else{warm};
        for (i,t) in tokens.iter().enumerate(){
            mix(&mut h,i as u64);
            let b=if mode.starts_with("positions") || mode=="cold-positions"{
                positions(t,|b,p|{pos(&mut h,b,p);seen+=1;if mode=="positions-early"&&p>=12{Flow::Break}else{Flow::Continue}})
            }else{
                events(t,|_,e,p|{event(&mut h,e);seen+=1;if (mode=="events-early"||mode=="cold-events-early")&&p>=12{Flow::Break}else{Flow::Continue}})
            };black_box(b);
        }
    }
    (now.elapsed().as_nanos(),h,seen,validated)
}
fn main(){
    let path=std::env::args().nth(1).unwrap();let now=Instant::now();
    let c=load(&path);let load_ns=now.elapsed().as_nanos();let now=Instant::now();
    let p:Vec<_>=c.starts.iter().map(proof).collect();let warm=prepare(&c,&p,"admit-shared");
    let prep_ns=now.elapsed().as_nanos();
    let word_data=decode_words(&c);
    let word_warm=prepare_words(&c,&word_data);
    let full_bytes=prepare_full_bytes(&c);
    audit(&c,&warm,&word_warm,&full_bytes);
    let (resident,peak)=rss();
    let n:usize=c.records.iter().map(|r|r.data.len()/2).sum();
    println!("ready\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",c.records.len(),n,load_ns,prep_ns,std::mem::size_of::<Token<'_>>(),std::mem::size_of::<WordToken<'_>>(),resident,peak);
    io::stdout().flush().unwrap();
    for line in io::stdin().lock().lines(){let mode=line.unwrap();let (ns,h,s,v)=run(&mode,&c,&p,&warm,&word_data,&word_warm,&full_bytes);
        let (resident,peak)=rss();
        println!("{mode}\t{ns}\t{h:016x}\t{s}\t{v}\t{resident}\t{peak}");io::stdout().flush().unwrap();}
}
