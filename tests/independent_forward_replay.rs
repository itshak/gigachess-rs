// SPDX-License-Identifier: MIT
#![cfg(feature = "replay-foundation")]
use gigachess::{Board, Flow, Move, fen::parse_fen, replay::foundation::*};

fn coherent(mut b: Board) -> [u8;96] {
    b.refresh_caches().unwrap();
    b.to_board96().unwrap()
}

#[test]
fn all_words_checked_and_certified() {
    let starts = [
        Board::startpos(),
        parse_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap(),
        parse_fen("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
        parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap(),
        parse_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap(),
        parse_fen("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap(),
    ];
    for start in &starts {
        let shared = ValidatedReplayStart::new(start).unwrap();
        for word in 0..=u16::MAX {
            let data = word.to_le_bytes();
            let words=[word];
            let full=CertifiedBytes::certify(start,&data,true).err().map(|e|format!("{e:?}"));
            let mv = Move::from_word(word);
            let mut legacy = *start;
            let legacy_ok = gigachess::move_event::MoveEvent::from_validated(start, mv).is_some()
                && legacy.play(mv).is_ok();
            assert_eq!(full.is_none(), legacy_ok, "legacy admission {word:04x}");
            let optimized=CertifiedBytes::certify_checked(start,&data,true).err().map(|e|format!("{e:?}"));
            let shared_full=SharedStartCertifiedBytes::certify_checked(start,&data,true).err().map(|e|format!("{e:?}"));
            let native_words=CertifiedMoves::certify_checked(start,&words,true).err().map(|e|format!("{e:?}"));
            assert_eq!(full,optimized,"copied byte {word:04x}");
            assert_eq!(full,shared_full,"borrowed byte {word:04x}");
            assert_eq!(full,native_words,"copied word {word:04x}");

            let ref_admit = shared.certify_fast(&data, true);
            let new_admit = shared.certify_independent(&data, true);
            match (ref_admit,new_admit) {
                (Ok(_),Ok(_))=>{},
                (Err(a),Err(b))=>assert_eq!(format!("{a:?}"),format!("{b:?}"),"{word:04x}"),
                _=>panic!("admission mismatch {word:04x}"),
            }
            let mut direct=*start;
            let original=start.to_board96().unwrap();
            let direct_result=direct.play_fast_event_independent(Move::from_word(word));
            let mut e1 = None;
            let mut e2 = None;
            let a = replay_checked_prefix(start, &data, true, |_,e,_| { e1=Some(e); Flow::Continue });
            let b = replay_checked_prefix_independent(start, &data, true, |_,e,_| { e2=Some(e); Flow::Continue });
            match (a,b) {
                (Ok((x,n)),Ok((y,m))) => {
                    assert_eq!((n,e1,coherent(x)),(m,e2,coherent(y)), "{word:04x}");
                    assert_eq!(direct_result.unwrap(),e1.unwrap());
                    assert_eq!(coherent(direct),coherent(x));
                    let c = shared.certify_fast(&data,true).unwrap();
                    let v = c.replay_fast_events_independent(|b,e,i| {
                        assert_eq!(Some(e),e1);
                        assert_eq!(i,1);
                        assert_eq!(coherent(*b),coherent(x));
                        Flow::Continue
                    });
                    assert_eq!(coherent(v),coherent(x));
                    let v=c.replay_fast_events_directory(|b,e,i| {
                        assert_eq!(Some(e),e1);
                        assert_eq!(i,1);
                        assert_eq!(coherent(*b),coherent(x));
                        Flow::Continue
                    });
                    assert_eq!(coherent(v),coherent(x));
                    let v = c.replay_positions_independent(|_,_| Flow::Continue);
                    assert_eq!(coherent(v),coherent(x));
                    let words = [word];
                    let c = CertifiedMoves::certify_fast(start,&words,true).unwrap();
                    assert_eq!(coherent(c.replay_fast_events_independent(|_,e,_| {
                        assert_eq!(Some(e),e1); Flow::Continue
                    })),coherent(x));
                }
                (Err(x),Err(y)) => {
                    assert_eq!(format!("{x:?}"),format!("{y:?}"),"{word:04x}");
                    assert!(direct_result.is_err());
                    assert_eq!(direct.to_board96().unwrap(),original,"mutation on failure {word:04x}");
                },
                _ => panic!("different result at {word:04x}"),
            }
        }
    }
}

#[test]
fn stopped_suffix_and_poll_boundaries() {
    let start = Board::startpos();
    let moves = [Move::NULL.word(), Move::NULL.word()];
    let data: Vec<_> = moves.iter().flat_map(|w|w.to_le_bytes()).collect();
    for fail in 0..=3 {
        let mut a=0; let mut b=0;
        let mut observed_a=Vec::new(); let mut observed_b=Vec::new();
        let x=replay_checked_observe_full(&start,&data,true,|p,e,i|{
            observed_a.push((coherent(*p),e,i)); Ok(Flow::Break)
        },||{let i=a;a+=1;if i==fail {Err(i)}else{Ok(())}});
        let y=replay_checked_observe_full_independent(&start,&data,true,|p,e,i|{
            observed_b.push((coherent(*p),e,i)); Ok(Flow::Break)
        },||{let i=b;b+=1;if i==fail {Err(i)}else{Ok(())}});
        assert_eq!((a,observed_a),(b,observed_b));
        match (x,y) {
            (Ok(x),Ok(y)) => assert_eq!((coherent(x.terminal),x.observed_plies,x.validated_plies),(coherent(y.terminal),y.observed_plies,y.validated_plies)),
            (Err(x),Err(y)) => assert_eq!(format!("{x:?}"),format!("{y:?}")),
            _ => panic!("different cancellation result"),
        }
    }
}

#[test]
fn all_960_multi_ply_and_shared_word_byte_parity() {
    use gigachess::{Variant, fen::parse_fen_with_variant, move_event::MoveEvent};
    let mut seed=0x96020261215u64;
    let mut total=0usize;
    for fen in include_str!("data/independent-chess960-starts.fen").lines() {
        let start=parse_fen_with_variant(fen,Variant::Chess960).unwrap();
        let mut reference=start;
        let mut expected=Vec::new();
        let mut words=Vec::new();
        for _ in 0..80 {
            let moves=reference.legal_moves();
            if moves.is_empty(){break;}
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mv=moves[(seed>>32) as usize % moves.len()];
            let event=MoveEvent::from_validated(&reference,mv).unwrap();
            reference.play(mv).unwrap();
            words.push(mv.word());
            expected.push((reference.to_board96().unwrap(),event));
        }
        total+=words.len();
        let data:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        let shared=ValidatedReplayStart::new(&start).unwrap();
        let w=shared.certify_words_fast(&words,false).unwrap();
        let b=shared.certify_fast(&data,false).unwrap();
        assert!(w.is_same_borrow(&start,&words));
        let copied=words.clone();
        assert!(!w.is_same_borrow(&start,&copied));
        let verify=|p:&Board,e,i:usize|{
            assert_eq!((coherent(*p),e),expected[i-1]);
            Flow::Continue
        };
        assert_eq!(coherent(w.replay_fast_events_independent(verify)),coherent(reference));
        assert_eq!(coherent(b.replay_fast_events_independent(verify)),coherent(reference));
        assert_eq!(coherent(b.replay_fast_events_directory(verify)),coherent(reference));
        let prepared=shared.prepare_directory();
        assert_eq!(coherent(w.replay_fast_events_directory(verify)),coherent(reference));
        assert_eq!(coherent(w.replay_fast_events_prepared_directory(&prepared,verify).unwrap()),coherent(reference));
        assert_eq!(coherent(b.replay_fast_events_prepared_directory(&prepared,verify).unwrap()),coherent(reference));
        let verify_pos=|p:&Board,i:usize|{
            assert_eq!(coherent(*p),if i==0 {coherent(start)}else{expected[i-1].0});
            Flow::Continue
        };
        assert_eq!(coherent(w.replay_positions_independent(verify_pos)),coherent(reference));
        assert_eq!(coherent(w.replay_positions_directory(verify_pos)),coherent(reference));
        assert_eq!(coherent(w.replay_positions_prepared_directory(&prepared,verify_pos).unwrap()),coherent(reference));
        assert_eq!(coherent(b.replay_positions_independent(verify_pos)),coherent(reference));
        assert_eq!(coherent(b.replay_positions_directory(verify_pos)),coherent(reference));
        assert_eq!(coherent(b.replay_positions_prepared_directory(&prepared,verify_pos).unwrap()),coherent(reference));
        let verify_full=|p:&Board,i:usize|{
            assert_eq!(p.to_board96().unwrap(),if i==0 {coherent(start)}else{expected[i-1].0});
            Flow::Continue
        };
        assert_eq!(w.replay_full(verify_full).to_board96().unwrap(),coherent(reference));
        assert_eq!(b.replay_full(verify_full).to_board96().unwrap(),coherent(reference));
        let outcome=replay_checked_observe_full_independent(&start,&data,false,|p,e,i|Ok::<_,()>(verify(p,e,i)),||Ok(())).unwrap();
        assert_eq!(coherent(outcome.terminal),coherent(reference));
        assert_eq!(outcome.validated_plies,words.len());
    }
    assert!(total>60_000);
    eprintln!("Chess960 multi-ply qualification: {total} plies");
}

#[test]
fn sparse_chess960_castling_every_start_and_direction() {
    use gigachess::{Variant, Role, Color, Square, fen::parse_fen_with_variant, move_event::{MoveEvent,MoveAction}};
    fn rank(row: &[u8;8])->String{
        let mut s=String::new();let mut n=0;
        for &c in row{
            if c==b'.'{n+=1;}else{if n>0{s.push(char::from(b'0'+n));n=0;}s.push(c as char);}
        }
        if n>0{s.push(char::from(b'0'+n));}s
    }
    let mut total=0;
    for fen in include_str!("data/independent-chess960-starts.fen").lines(){
        let last=fen.split_whitespace().next().unwrap().rsplit('/').next().unwrap().as_bytes();
        let k=last.iter().position(|&c|c==b'K').unwrap();
        for rook in (0..8).filter(|&i|last[i]==b'R'){
            for side in [Color::White,Color::Black] {
                let mut home=[b'.';8];home[k]=b'K';home[rook]=b'R';
                let enemy_file=(0..8).find(|&i|i!=rook&&i!=k).unwrap();
                let mut enemy=[b'.';8];enemy[enemy_file]=b'K';
                let (r8,r1,stm,right,base)=if side==Color::White{
                    (rank(&enemy).to_ascii_lowercase(),rank(&home),"w",char::from(b'A'+rook as u8),0)
                }else{
                    (rank(&home).to_ascii_lowercase(),rank(&enemy),"b",char::from(b'a'+rook as u8),56)
                };
                let fen=format!("{r8}/8/8/8/8/8/8/{r1} {stm} {right} - 65534 65534");
                let start=parse_fen_with_variant(&fen,Variant::Chess960).unwrap();
                let mv=Move::quiet(Square::new(base+k as u8),Square::new(base+rook as u8));
                let event=MoveEvent::legal(&start,mv).unwrap_or_else(||panic!("castle should be legal {fen}"));
                match event.action{
                    MoveAction::Piece{to,castle_rook:Some(r),mover,..}=>{
                        assert_eq!(mover.role,Role::King);
                        assert_eq!(to,Square::new(base+if rook>k{6}else{2}));
                        assert_eq!(r.from,Square::new(base+rook as u8));
                        assert_eq!(r.to,Square::new(base+if rook>k{5}else{3}));
                    }
                    _=>panic!("missing castling facts")
                }
                let mut reference=start;reference.play(mv).unwrap();
                let bytes=mv.word().to_le_bytes();
                let shared=ValidatedReplayStart::new(&start).unwrap();
                let cert=shared.certify_independent(&bytes,false).unwrap();
                let result=cert.replay_fast_events_independent(|b,e,i|{
                    assert_eq!((coherent(*b),e,i),(coherent(reference),event,1));Flow::Continue
                });
                assert_eq!(coherent(result),coherent(reference));
                let result=cert.replay_fast_events_directory(|b,e,i|{
                    assert_eq!((coherent(*b),e,i),(coherent(reference),event,1));Flow::Continue
                });
                assert_eq!(coherent(result),coherent(reference));
                let (result,n)=replay_checked_prefix_independent(&start,&bytes,false,|b,e,i|{
                    assert_eq!((coherent(*b),e,i),(coherent(reference),event,1));Flow::Continue
                }).unwrap();
                assert_eq!((coherent(result),n),(coherent(reference),1));
                total+=1;
            }
        }
    }
    assert_eq!(total,3840);
}

#[test]
fn cancellation_and_malformed_suffix_ordering() {
    use gigachess::Square;
    let start=Board::startpos();
    let m=|a:&str,b:&str| Move::quiet(Square::from_alg(a).unwrap(),Square::from_alg(b).unwrap());
    let legal=[m("e2","e4"),m("e7","e5"),m("g1","f3"),m("b8","c6")];
    for corruption in [None,Some(2usize),Some(3usize)] {
        let mut words:Vec<_>=legal.iter().map(|m|m.word()).collect();
        if let Some(i)=corruption {words[i]=0xeeee;}
        let bytes:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        for stop in 1..=5 {
            for cancel in 0..=5 {
                for fail_observer in 1..=5 {
                    let run=|independent:bool|{
                        let mut calls=Vec::new();let mut polls=0;
                        let mut observe=|b:&Board,e,i|{
                            calls.push((coherent(*b),e,i));
                            if i==fail_observer{Err(100+i)}
                            else if i==stop{Ok(Flow::Break)}else{Ok(Flow::Continue)}
                        };
                        let mut poll=||{let i=polls;polls+=1;if i==cancel{Err(i)}else{Ok(())}};
                        let result=if independent{
                            replay_checked_observe_full_independent(&start,&bytes,false,&mut observe,&mut poll)
                        }else{replay_checked_observe_full(&start,&bytes,false,&mut observe,&mut poll)};
                        let result=result.map(|r|(coherent(r.terminal),r.observed_plies,r.validated_plies)).map_err(|e|format!("{e:?}"));
                        (result,calls,polls)
                    };
                    assert_eq!(run(false),run(true),"corruption={corruption:?}, stop={stop}, cancel={cancel}, fail={fail_observer}");
                }
            }
        }
    }
}

#[test]
fn admitted_real_game_corpus_exact_replay() {
    use gigachess::move_event::MoveEvent;
    fn conventional_uci(b:&Board,m:Move)->String {
        if m.from()==b.king_square(b.turn()) && b.occ_color(b.turn()) & (1u64<<m.to().index())!=0 {
            let to=Square::from_coords(if m.to().file()>m.from().file(){6}else{2},m.from().rank());
            return format!("{}{}",m.from(),to);
        }
        m.to_string()
    }
    use gigachess::Square;
    let start=Board::startpos();
    let shared=ValidatedReplayStart::new(&start).unwrap();
    let mut games=0;let mut plies=0;
    for line in include_str!("data/lichess-2013-01-first300.uci").lines() {
        let mut b=start;let mut words=Vec::new();let mut expected=Vec::new();
        for token in line.split_ascii_whitespace() {
            let m=b.legal_moves().into_iter().find(|&m|conventional_uci(&b,m)==token).unwrap();
            let event=MoveEvent::from_validated(&b,m).unwrap();
            b.play(m).unwrap();
            expected.push((coherent(b),event));words.push(m.word());
        }
        let bytes:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        let cert=shared.certify_independent(&bytes,false).unwrap();
        let check=|b:&Board,e,i:usize|{
            assert_eq!((coherent(*b),e),expected[i-1]);Flow::Continue
        };
        assert_eq!(coherent(cert.replay_fast_events_independent(check)),coherent(b));
        assert_eq!(coherent(cert.replay_fast_events_directory(check)),coherent(b));
        let outcome=replay_checked_observe_full_independent(&start,&bytes,false,
            |b,e,i|Ok::<_,()>(check(b,e,i)),||Ok(())).unwrap();
        assert_eq!(coherent(outcome.terminal),coherent(b));
        assert_eq!(outcome.validated_plies,words.len());
        let c=shared.certify_words_independent(&words,false).unwrap();
        assert_eq!(coherent(c.replay_fast_events_independent(check)),coherent(b));
        plies+=words.len();games+=1;
    }
    assert_eq!((games,plies),(300,18954));
}

#[test]
fn varied_positions_checked_negative_differential() {
    let mut seed=0x8a6c15f270091234u64;
    let mut compared=0;
    for fen in include_str!("data/independent-chess960-starts.fen").lines().step_by(8) {
        let mut b=gigachess::fen::parse_fen_with_variant(fen,gigachess::Variant::Chess960).unwrap();
        for ply in 0..70 {
            if ply%5==0 {
                let start=coherent(b);
                for _ in 0..80 {
                    seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    // Half ordinary words, half unrestricted packed words.
                    let raw=(seed>>32) as u16;
                    let word=if compared%2==0 {raw & 0x0fff}else{raw};
                    let mv=Move::from_word(word);
                    let mut actual=b;
                    let mut expected=b;
                    let reference=gigachess::move_event::MoveEvent::from_validated(&expected,mv)
                        .filter(|_| expected.play_fast(mv).is_ok());
                    let result=actual.play_fast_event_independent(mv);
                    match (reference,result) {
                        (Some(e),Ok(a))=>assert_eq!((e,coherent(expected)),(a,coherent(actual))),
                        (None,Err(_))=>assert_eq!(actual.to_board96().unwrap(),start),
                        _=>panic!("legality mismatch at {word:04x}, {}",b.to_fen()),
                    }
                    compared+=1;
                }
            }
            let legal=b.legal_moves();
            if legal.is_empty(){break;}
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            b.play(legal[(seed>>32) as usize % legal.len()]).unwrap();
        }
    }
    assert!(compared>125000);
    eprintln!("varied position negative comparisons: {compared}");
}


#[test]
fn prepared_directory_requires_exact_start_borrow() {
    let start=Board::startpos();
    let equal_copy=start;
    let first=ValidatedReplayStart::new(&start).unwrap();
    let second=ValidatedReplayStart::new(&equal_copy).unwrap();
    let prepared=first.prepare_directory();
    let empty=[];
    let c=second.certify_fast(&empty,false).unwrap();
    assert!(c.replay_fast_events_prepared_directory(&prepared,|_,_,_|panic!("unexpected callback")).is_none());
    assert!(c.replay_positions_prepared_directory(&prepared,|_,_|panic!("unexpected callback")).is_none());
    let c=first.certify_fast(&empty,false).unwrap();
    assert_eq!(coherent(c.replay_positions_prepared_directory(&prepared,|_,i|{assert_eq!(i,0);Flow::Break}).unwrap()),coherent(start));
}

#[test]
fn directory_exception_followed_by_ordinary_moves() {
    use gigachess::{Square,Role,Variant,fen::parse_fen_with_variant,move_event::MoveEvent};
    let sq=|s:&str|Square::from_alg(s).unwrap();
    let cases=[
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1",Move::quiet(sq("e5"),sq("d6")),Variant::Standard),
        ("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1",Move::new(sq("a7"),sq("b8"),Some(Role::Knight)),Variant::Standard),
        ("4k3/P7/8/8/8/8/8/4K3 w - - 0 1",Move::new(sq("a7"),sq("a8"),Some(Role::Queen)),Variant::Standard),
        ("4k3/8/8/8/8/8/8/5KR1 w G - 0 1",Move::quiet(sq("f1"),sq("g1")),Variant::Chess960),
        ("4k3/8/8/8/8/8/8/6KR w H - 0 1",Move::quiet(sq("g1"),sq("h1")),Variant::Chess960),
        ("4k3/8/8/8/8/8/8/4KR2 w F - 0 1",Move::quiet(sq("e1"),sq("f1")),Variant::Chess960),
    ];
    let mut seed=123456789u64;
    for (fen,first,variant) in cases.into_iter().chain(core::iter::once(("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",Move::NULL,Variant::Standard))) {
        let start=parse_fen_with_variant(fen,variant).unwrap();
        let mut b=start;
        let mut words=Vec::new();let mut expected=Vec::new();
        for ply in 0..32 {
            let m=if ply==0 {first}else {
                let legal=b.legal_moves();if legal.is_empty(){break;}
                seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                legal[(seed>>32)as usize%legal.len()]
            };
            let event=MoveEvent::from_validated(&b,m).unwrap();b.play(m).unwrap();
            words.push(m.word());expected.push((coherent(b),event));
        }
        let data:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        let shared=ValidatedReplayStart::new(&start).unwrap();let prepared=shared.prepare_directory();
        let c=shared.certify_independent(&data,true).unwrap();
        let w=shared.certify_words_independent(&words,true).unwrap();
        let check=|p:&Board,e,i:usize|{assert_eq!((coherent(*p),e),expected[i-1]);Flow::Continue};
        assert_eq!(coherent(c.replay_fast_events_directory(check)),coherent(b));
        assert_eq!(coherent(w.replay_fast_events_prepared_directory(&prepared,check).unwrap()),coherent(b));
        for stop in [1,3,words.len()+1] {
            let outcome=replay_checked_observe_full_independent(&start,&data,true,
                |p,e,i|{check(p,e,i);Ok::<_,()>(if i>=stop {Flow::Break}else{Flow::Continue})},||Ok(())).unwrap();
            assert_eq!(coherent(outcome.terminal),coherent(b));
            assert_eq!(outcome.observed_plies,words.len().min(stop));
            assert_eq!(outcome.validated_plies,words.len());
        }
        let mut malformed=data.clone();malformed.extend_from_slice(&0xeeeeu16.to_le_bytes());
        let result=replay_checked_observe_full_independent(&start,&malformed,true,
            |p,e,i|{check(p,e,i);Ok::<_,()>(Flow::Break)},||Ok(()));
        assert!(matches!(result,Err(CheckedObservationError::Input(CertificationError::InvalidMove{ply})) if ply==words.len()));

    }
}

#[test]
fn checked_admission_framing_and_exact_stream_binding() {
    let start=Board::startpos();
    let words=[Move::NULL.word(),Move::NULL.word()];
    let bytes:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
    let c=CertifiedBytes::certify_checked(&start,&bytes,true).unwrap();
    assert!(c.is_same_borrow(&bytes));
    assert!(!c.is_same_borrow(&bytes.clone()));
    assert_eq!(coherent(c.replay_full(|_,_|Flow::Continue)),coherent(CertifiedBytes::certify(&start,&bytes,true).unwrap().replay_full(|_,_|Flow::Continue)));
    let e=|x:Option<CertificationError>|x.map(|e|format!("{e:?}"));
    for data in [&bytes[..],&bytes[..3],&bytes[..0]] {
        for null in [false,true] {
            assert_eq!(e(CertifiedBytes::certify(&start,data,null).err()),e(CertifiedBytes::certify_checked(&start,data,null).err()));
            assert_eq!(e(SharedStartCertifiedBytes::certify(&start,data,null).err()),e(SharedStartCertifiedBytes::certify_checked(&start,data,null).err()));
        }
    }
    for null in [false,true] {
        assert_eq!(e(CertifiedMoves::certify(&start,&words,null).err()),e(CertifiedMoves::certify_checked(&start,&words,null).err()));
    }
}

#[test]
fn prepared_rights_are_square_bound_and_never_recreated() {
    use gigachess::{Square,move_event::MoveEvent};
    let start=parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    let sq=|s:&str|Square::from_alg(s).unwrap();
    let shared=ValidatedReplayStart::new(&start).unwrap();
    let prepared=shared.prepare_directory();
    let cases=[
        (vec![("a1","a2"),("a8","a7"),("a2","a1"),("a7","a8"),
              ("e1","e2"),("e8","e7"),("e2","e1"),("e7","e8")],
         vec![13u8,5,5,5,4,0,0,0]),
        (vec![("a1","a8"),("e8","e7"),("a8","a1")],vec![5u8,1,1]),
    ];
    for (sequence,rights) in cases {
        let mut b=start;
        let mut words=Vec::new();let mut expected=Vec::new();
        for ((from,to),mask) in sequence.into_iter().zip(rights) {
            let m=Move::quiet(sq(from),sq(to));
            let event=MoveEvent::from_validated(&b,m).unwrap();
            b.play(m).unwrap();
            assert_eq!(b.castling_rights(),mask);
            words.push(m.word());expected.push((coherent(b),event));
        }
        let data:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        let word_cert=shared.certify_words_independent(&words,false).unwrap();
        let byte_cert=shared.certify_independent(&data,false).unwrap();
        let check=|p:&Board,e,i:usize|{assert_eq!((coherent(*p),e),expected[i-1]);Flow::Continue};
        assert_eq!(coherent(word_cert.replay_fast_events_prepared_directory(&prepared,check).unwrap()),coherent(b));
        assert_eq!(coherent(byte_cert.replay_fast_events_prepared_directory(&prepared,check).unwrap()),coherent(b));
    }
}

#[test]
fn directory_word_byte_callback_boundaries() {
    use gigachess::{Square,move_event::MoveEvent};
    let start=Board::startpos();
    let same_value=start;
    let shared=ValidatedReplayStart::new(&start).unwrap();
    let other=ValidatedReplayStart::new(&same_value).unwrap();
    let prepared=shared.prepare_directory();
    let wrong=other.prepare_directory();
    let sq=|s:&str|Square::from_alg(s).unwrap();
    let moves=[Move::quiet(sq("e2"),sq("e4")),Move::NULL,
        Move::quiet(sq("g1"),sq("f3")),Move::quiet(sq("g8"),sq("f6"))];
    let mut reference=start;
    let mut events=Vec::new();
    let mut states=vec![coherent(start)];
    for m in moves {
        events.push(MoveEvent::from_validated(&reference,m).unwrap());
        reference.play(m).unwrap();
        states.push(coherent(reference));
    }
    let words=moves.map(|m|m.word());
    for n in 0..=words.len() {
        let words=&words[..n];
        let data:Vec<_>=words.iter().flat_map(|w|w.to_le_bytes()).collect();
        let w=shared.certify_words_independent(words,true).unwrap();
        let b=shared.certify_independent(&data,true).unwrap();
        assert!(w.replay_fast_events_prepared_directory(&wrong,|_,_,_|panic!("wrong start")).is_none());
        assert!(w.replay_positions_prepared_directory(&wrong,|_,_|panic!("wrong start")).is_none());
        for stop in 0..=n+1 {
            let mut seen=Vec::new();
            let mut check=|p:&Board,e,i:usize| {
                assert_eq!((coherent(*p),e),(states[i],events[i-1]));
                seen.push(i);
                if i>=stop {Flow::Break}else{Flow::Continue}
            };
            let expected=n.min(stop.max(1));
            let end=w.replay_fast_events_directory(&mut check);
            assert_eq!(coherent(end),states[expected]);
            assert_eq!(seen,(1..=expected).collect::<Vec<_>>());
            seen.clear();
            let mut check=|p:&Board,e,i:usize|{
                assert_eq!((coherent(*p),e),(states[i],events[i-1]));
                seen.push(i);
                if i>=stop {Flow::Break}else{Flow::Continue}
            };
            let end=b.replay_fast_events_prepared_directory(&prepared,&mut check).unwrap();
            assert_eq!(coherent(end),states[expected]);
            assert_eq!(seen,(1..=expected).collect::<Vec<_>>());
            let expected=n.min(stop);
            let mut seen=Vec::new();
            let mut check=|p:&Board,i:usize|{
                assert_eq!(coherent(*p),states[i]);seen.push(i);
                if i>=stop {Flow::Break}else{Flow::Continue}
            };
            let end=b.replay_positions_directory(&mut check);
            assert_eq!(coherent(end),states[expected]);
            assert_eq!(seen,(0..=expected).collect::<Vec<_>>());
            seen.clear();
            let mut check=|p:&Board,i:usize|{
                assert_eq!(coherent(*p),states[i]);seen.push(i);
                if i>=stop {Flow::Break}else{Flow::Continue}
            };
            let end=w.replay_positions_prepared_directory(&prepared,&mut check).unwrap();
            assert_eq!(coherent(end),states[expected]);
            assert_eq!(seen,(0..=expected).collect::<Vec<_>>());
        }
    }
}
