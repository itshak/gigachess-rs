// SPDX-License-Identifier: MIT
//! Final candidate gate: real public mainlines, native state/undo, SAN and UCI.
use gigachess::{Board,Move,Role,Color,Square,fen::parse_fen,san};
use shakmaty::{Chess,Position,CastlingMode,EnPassantMode,uci::UciMove,zobrist::Zobrist64,san::SanPlus};
use std::collections::HashSet;

fn uci(b:&Board,m:Move)->String {
    let s=m.to_string();
    if m.from()!=b.king_square(b.turn()){return s;}
    match s.as_str(){"e1h1"=>"e1g1".into(),"e1a1"=>"e1c1".into(),"e8h8"=>"e8g8".into(),"e8a8"=>"e8c8".into(),_=>s}
}
fn same_perft_state(a:&Board,b:&Board) {
    assert_eq!(a.turn(),b.turn());assert_eq!(a.castling_rights(),b.castling_rights());
    assert_eq!(a.en_passant(),b.en_passant());assert_eq!(a.checkers_bb(),b.checkers_bb());
    for c in [Color::White,Color::Black] {
        assert_eq!(a.occ_color(c),b.occ_color(c));assert_eq!(a.king_square(c),b.king_square(c));
        for r in [Role::Pawn,Role::Knight,Role::Bishop,Role::Rook,Role::Queen,Role::King] {
            assert_eq!(a.piece_bb(c,r),b.piece_bb(c,r));
        }
    }
}
#[test]
fn real_games_exact_san_legal_and_undo() {
    let mut positions=0;
    let mut compared=0;
    let mut rng=0x90abcd12abcd3456u64;
    for line in include_str!("../benchmarks/competitive/data/lichess-2013-01-first300.uci").lines(){
        let mut g=Board::startpos();let mut s=Chess::default();
        for token in line.split_ascii_whitespace(){
            positions+=1;
            let gm=g.legal_moves();
            let sm=s.legal_moves();
            let legal:HashSet<_>=gm.iter().map(|m|m.word()).collect();
            assert_eq!(gm.len(),sm.len());
            let mut actual=None;
            for &m in &gm {
                compared+=1;
                let normalized=uci(&g,m);
                let parsed:UciMove=normalized.parse().unwrap();
                let reference=parsed.to_move(&s).unwrap();
                let text=SanPlus::from_move(s.clone(),reference).to_string();
                let rendered=san::move_to_san(&g,m).unwrap();
                assert_eq!(rendered.as_str(),text);
                assert_eq!(san::san_to_move(&g,&text),Some(m));
                assert!(g.is_legal(m));
                if normalized==token {actual=Some((m,reference));}
                // Test exact reversible state for every legal move, including
                // promotions, en passant, captures, and canonical castling.
                let mut full=g;let undo=full.make_move_unchecked(m);
                #[cfg(feature="exp-child-copy")]
                assert_eq!(g.child_after_unchecked(m),full);
                #[cfg(feature="exp-prepared-move")]
                {
                    let mut prepared=g;
                    let token=g.prepare_move_unchecked(m);
                    let pu=prepared.make_prepared_unchecked(token);
                    assert_eq!(prepared,full);
                    prepared.unmake_move(m,pu);assert_eq!(prepared,g);
                }
                assert_eq!(full.zobrist(),full.zobrist_full());
                let mut slim=g;let pu=slim.make_move_perft(m);
                same_perft_state(&full,&slim);
                slim.unmake_move_perft(m,pu);assert_eq!(slim,g);
                full.unmake_move(m,undo);assert_eq!(full,g);
            }
            // Include negative legality tests; null is intentionally not in
            // the generated list, and encoded promotions are handled above.
            for _ in 0..12 {
                rng^=rng<<13;rng^=rng>>7;rng^=rng<<17;
                let m=Move::quiet(Square((rng&63) as u8),Square(((rng>>6)&63) as u8));
                assert_eq!(g.is_legal(m),legal.contains(&m.word()),"illegal/valid disagreement at {}",g.to_fen());
                #[cfg(any(feature="exp-checked-direct",feature="exp-checked-known"))]
                {
                    let mut checked=g;
                    let result=checked.play(m);
                    assert_eq!(result.is_ok(),legal.contains(&m.word()));
                    if let Ok(u)=result{checked.unmake_move(m,u);}
                    assert_eq!(checked,g);
                }
            }
            let (m,reference)=actual.expect("corpus move must exist");
            g.play(m).unwrap();s.play_unchecked(reference);
            assert_eq!(g.zobrist(),s.zobrist_hash::<Zobrist64>(EnPassantMode::PseudoLegal).0);
            assert_eq!(g.repetition_key(),s.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0);
            assert_eq!(g.to_fen(),shakmaty::fen::Fen::from_position(&s,EnPassantMode::Always).to_string());
        }
    }
    assert_eq!(positions,18954);
    assert!(compared>400000);
    eprintln!("verified {positions} positions, {compared} legal move SAN/undo transitions");
}

#[test]
fn static_slider_exhaustive_relevant_blockers() {
    fn ray(s:u8,occ:u64,diag:bool)->u64{
        let dirs=if diag{[(1,1),(1,-1),(-1,1),(-1,-1)]}else{[(1,0),(-1,0),(0,1),(0,-1)]};
        let mut a=0u64;
        for (df,dr) in dirs{
            let(mut f,mut r)=(s as i32%8+df,s as i32/8+dr);
            while (0..8).contains(&f)&&(0..8).contains(&r){
                let b=1u64<<(r*8+f);a|=b;if occ&b!=0{break;}f+=df;r+=dr;
            }
        }
        a
    }
    let tables=gigachess::attacks::tables();
    for sq in 0..64u8{
        for diag in [false,true]{
            let mask=if diag{tables.bishop.mask[sq as usize]}else{tables.rook.mask[sq as usize]};
            let mut occ=0u64;
            loop{
                let actual=if diag{gigachess::attacks::bishop_attacks(sq,occ)}else{gigachess::attacks::rook_attacks(sq,occ)};
                assert_eq!(actual,ray(sq,occ,diag));
                occ=occ.wrapping_sub(mask)&mask;if occ==0{break;}
            }
        }
    }
}

#[test]
fn chess960_reversible_special_moves(){
    for f in ["7k/8/8/8/8/8/8/2RKR3 w Q - 0 1",
              "7k/8/8/8/8/8/8/3KR3 w K - 0 1",
              "r2k3r/8/8/8/8/8/8/R2K3R w HAha - 0 1"]{
        let b=parse_fen(f).unwrap();
        let s:Chess=shakmaty::fen::Fen::from_ascii(f.as_bytes()).unwrap().into_position(CastlingMode::Chess960).unwrap();
        for m in b.legal_moves(){
            let ref_m=UciMove::from_move(s.legal_moves().into_iter().find(|x|UciMove::from_move(*x,CastlingMode::Chess960).to_string()==m.to_string()).unwrap(),CastlingMode::Chess960);
            assert!(ref_m.to_move(&s).is_ok());
            let mut child=b;let undo=child.make_move_unchecked(m);child.unmake_move(m,undo);assert_eq!(child,b);
        }
    }
}

#[cfg(feature="exp-uci-direct")]
#[test]
fn direct_uci_matches_display_for_every_word(){
    for word in 0..=u16::MAX{let m=Move::from_word(word);assert_eq!(m.to_uci_string(),m.to_string());}
}

#[cfg(feature="exp-full-visitor")]
#[test]
fn full_visitor_observes_identical_leaf_states() {
    fn reference(b:&Board,d:u32,out:&mut Vec<Board>){
        if d==0{out.push(*b);return;}
        for m in b.legal_moves(){let mut c=*b;c.make_move_perft(m);reference(&c,d-1,out);}
    }
    for b in [Board::startpos(),parse_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap(),parse_fen("4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap()]{
        for d in 0..=2{
            let mut expected=Vec::new();reference(&b,d,&mut expected);
            let mut actual=Vec::new();let n=b.visit_perft_leaves(d,&mut |leaf|actual.push(*leaf));
            assert_eq!(n,expected.len() as u64);
            assert_eq!(actual,expected);
        }
    }
}

#[cfg(any(feature="exp-nibble-role",feature="exp-role-planes",feature="exp-kingless-board",feature="exp-slider-planes"))]
#[test]
fn redundant_role_storage_matches_bitboards_and_fen(){
    assert!(parse_fen("4k3/8/8/8/8/8/8/3KK3 w - - 0 1").is_err());
    assert!(parse_fen("4k3/8/8/8/8/8/8/8 w - - 0 1").is_err());
    for sq in 0..64 {assert_eq!(Board::empty().piece_at(Square(sq)),None);}
    fn visit(b:&Board,depth:u8){
        for sq in 0..64{
            let mut expected=None;
            for c in [Color::Black,Color::White]{
                for r in [Role::Pawn,Role::Knight,Role::Bishop,Role::Rook,Role::Queen,Role::King]{
                    if b.piece_bb(c,r)&(1u64<<sq)!=0{expected=Some(gigachess::Piece::new(c,r));}
                }
            }
            assert_eq!(b.piece_at(Square(sq)),expected);
        }
        assert_eq!(b.zobrist(),b.zobrist_full());
        if depth!=0 {for m in b.legal_moves(){let mut child=*b;child.make_move_unchecked(m);visit(&child,depth-1);}}
    }
    visit(&Board::startpos(),2);
    visit(&parse_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap(),2);
}

#[cfg(feature="exp-uci-sort-key")]
#[test]
fn sorted_uci_matches_reference_including_promotions_and_960(){
    for fen in ["r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1","4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 1","4k3/8/8/8/8/8/8/1R1K3R w BH - 0 1"]{
        let b=parse_fen(fen).unwrap();
        let mut expected:Vec<_>=b.legal_moves().iter().map(|&m|if b.is_chess960(){m.to_string()}else{uci(&b,m)}).collect();
        expected.sort_unstable();assert_eq!(b.legal_moves_uci_sorted(),expected);
    }
}

/// Every legal Chess960 back rank, plus a stripped castling fixture for each.
/// The reference uses canonical king-to-rook UCI, not standard castling UCI.
#[test]
fn all_960_backranks_and_castling_parity(){
    fn rank_fen(rank:&[u8;8])->String{
        let mut out=String::new();let mut gap=0;
        for &p in rank{
            if p==b' ' {gap+=1;continue;}
            if gap!=0{out.push(char::from(b'0'+gap));gap=0;}
            out.push(char::from(p));
        }
        if gap!=0{out.push(char::from(b'0'+gap));}
        out
    }
    fn verify(fen:&str){
        let b=parse_fen(fen).unwrap_or_else(|e|panic!("{fen}: {e}"));
        let s:Chess=shakmaty::fen::Fen::from_ascii(fen.as_bytes()).unwrap().into_position(CastlingMode::Chess960).unwrap();
        let gm=b.legal_moves();let sm=s.legal_moves();
        let expected:HashSet<_>=sm.iter().map(|&m|UciMove::from_move(m,CastlingMode::Chess960).to_string()).collect();
        let actual:HashSet<_>=gm.iter().map(|m|m.to_string()).collect();
        assert_eq!(actual,expected,"{fen}");
        let mut ref_nodes=0;
        for m in sm{let mut child=s.clone();child.play_unchecked(m);ref_nodes+=child.legal_moves().len() as u64;}
        assert_eq!(b.perft(2),ref_nodes,"{fen}");
        for m in gm{
            let mut child=b;let u=child.make_move_unchecked(m);
            #[cfg(feature="exp-child-copy")]
            assert_eq!(b.child_after_unchecked(m),child);
            let mut reference=s.clone();let rm=m.to_string().parse::<UciMove>().unwrap().to_move(&reference).unwrap();reference.play_unchecked(rm);
            assert_eq!(child.checkers_bb(),reference.checkers().0,"{fen} {m}");
            assert_eq!(child.zobrist(),child.zobrist_full(),"{fen} {m}");
            let mut slim=b;let su=slim.make_move_perft(m);same_perft_state(&child,&slim);
            slim.unmake_move_perft(m,su);assert_eq!(slim,b);
            child.unmake_move(m,u);assert_eq!(child,b);
        }
    }
    let mut ranks=HashSet::new();
    for b1 in (0..8).step_by(2){for b2 in (1..8).step_by(2){
        for q in 0..8{if q==b1||q==b2{continue;}
            for n1 in 0..8{if [b1,b2,q].contains(&n1){continue;}
                for n2 in n1+1..8{if [b1,b2,q].contains(&n2){continue;}
                    let mut rank=[b' ';8];rank[b1]=b'B';rank[b2]=b'B';rank[q]=b'Q';rank[n1]=b'N';rank[n2]=b'N';
                    let remaining:Vec<_>=(0..8).filter(|&i|rank[i]==b' ').collect();
                    rank[remaining[0]]=b'R';rank[remaining[1]]=b'K';rank[remaining[2]]=b'R';
                    assert!(ranks.insert(rank));
                    let white=rank_fen(&rank);let black=white.to_ascii_lowercase();
                    let rights:String=[b'A'+remaining[2] as u8,b'A'+remaining[0] as u8,b'a'+remaining[2] as u8,b'a'+remaining[0] as u8].into_iter().map(char::from).collect();
                    verify(&format!("{black}/pppppppp/8/8/8/8/PPPPPPPP/{white} w {rights} - 0 1"));
                    let mut stripped=[b' ';8];stripped[remaining[0]]=b'R';stripped[remaining[1]]=b'K';stripped[remaining[2]]=b'R';
                    let mut bk=[b' ';8];let file=(0..8).find(|i|*i!=remaining[0]&&*i!=remaining[2]).unwrap();bk[file]=b'k';
                    verify(&format!("{}/8/8/8/8/8/8/{} w {} - 0 1",rank_fen(&bk),rank_fen(&stripped),&rights[..2]));
                }
            }
        }
    }}
    assert_eq!(ranks.len(),960);
}

#[cfg(feature="exp-sparse-role3")]
#[test]
fn sparse_role_board_size() {
    let expected=if cfg!(feature="exp-align32"){96}else if cfg!(feature="exp-align16")||cfg!(feature="exp-pawnless4"){80}else{72};
    assert_eq!(core::mem::size_of::<gigachess::Board>(),expected);
}

#[cfg(all(feature="exp-promo-checkers",feature="exp-full-visitor"))]
#[test]
fn promotion_checker_reuse_exact_children(){
    for fen in [
        "1r2k3/P7/8/8/8/8/7p/4K3 w - - 0 1",
        "1r2k3/P7/8/8/8/8/7p/4K3 b - - 0 1",
        "8/3P1k2/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/3p1K2/8 b - - 0 1",
    ]{
        let b=parse_fen(fen).unwrap();
        let mut reference=Vec::new();
        for m in b.legal_moves(){let mut c=b;c.make_move_perft(m);reference.push(c);}
        let mut actual=Vec::new();let n=b.visit_perft_leaves(1,&mut |leaf|actual.push(*leaf));
        assert_eq!(n,reference.len() as u64, "{fen}");
        assert_eq!(actual,reference,"{fen}");
    }
}

#[cfg(all(feature="exp-kingless-ray",feature="exp-unalign",not(feature="exp-slider-planes"),not(feature="exp-mailbox"),not(feature="exp-nibble-role"),not(feature="exp-role-planes")))]
#[test]
fn kingless_unaligned_layout_is_88_bytes(){
    assert_eq!(core::mem::size_of::<Board>(),88);
}

#[cfg(all(feature="exp-packed-meta",feature="exp-unalign",feature="exp-compact-board",not(feature="exp-kingless-board"),not(feature="exp-slider-planes"),not(feature="exp-mailbox"),not(feature="exp-nibble-role"),not(feature="exp-role-planes")))]
#[test]
fn packed_metadata_board_is_88_bytes(){
    assert_eq!(core::mem::size_of::<Board>(),88);
    let b=Board::startpos();
    assert_eq!(b.king_square(Color::White),Square(4));
    assert_eq!(b.king_square(Color::Black),Square(60));
    assert_eq!(b.zobrist(),b.zobrist_full());
    assert_eq!(b.to_fen(),"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(Board::empty().king_square(Color::White),Square(0));
    assert_eq!(Board::empty().king_square(Color::Black),Square(0));
}

#[cfg(all(feature="exp-leaf-check-delta",feature="exp-full-visitor"))]
#[test]
fn grouped_leaf_checkers_match_independent_transitions(){
    fn verify(b:&Board){
        let mut expected=Vec::new();
        for m in b.legal_moves(){let mut c=*b;c.make_move_perft(m);expected.push(c);}
        let mut actual=Vec::new();
        assert_eq!(b.visit_perft_leaves(1,&mut |leaf|actual.push(*leaf)),expected.len() as u64);
        assert_eq!(actual,expected,"{}",b.to_fen());
    }
    for fen in [
        "4k3/8/8/8/8/8/4R3/4K3 w - - 0 1",
        "4k3/8/8/8/1B6/8/4R3/4K3 w - - 0 1",
        "r2k3r/8/8/8/8/8/8/R2K3R w HAha - 0 1",
        "4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 1",
    ]{verify(&gigachess::fen::parse_fen_allow_illegal(fen).unwrap());}
    let mut n=0;
    for line in include_str!("../benchmarks/competitive/data/lichess-2013-01-first300.uci").lines(){
        let mut b=Board::startpos();
        for token in line.split_ascii_whitespace(){
            if n%7==0{verify(&b);}
            let m=b.legal_moves().into_iter().find(|&m|uci(&b,m)==token).unwrap();
            b.make_move_unchecked(m);
            n+=1;
        }
    }
    assert_eq!(n,18954);
}

#[cfg(all(feature="exp-implicit-queen",feature="exp-unalign",not(feature="exp-packed-meta"),not(feature="exp-slider-planes"),not(feature="exp-nibble-role"),not(feature="exp-mailbox"),not(feature="exp-role-planes")))]
#[test]
fn queen_implicit_layout_is_88_bytes(){
    assert_eq!(core::mem::size_of::<Board>(),88);
}

#[cfg(feature="exp-checker-predict")]
#[test]
fn predicted_checkers_match_fresh_attacks_on_permissive_positions(){
    for fen in [
        "4k3/8/8/8/8/8/4R3/4K3 w - - 0 1",
        "4k3/8/8/8/1B6/8/4R3/4K3 w - - 0 1",
        "4k3/8/8/3p4/4P3/8/4R3/4K3 w - - 0 1",
        "4k3/8/8/8/3n4/2N5/4R3/4K3 w - - 0 1",
        "r2k3r/8/8/8/8/8/8/R2K3R w HAha - 0 1",
        "4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 1",
    ]{
        let b=gigachess::fen::parse_fen_allow_illegal(fen).unwrap();
        for m in b.legal_moves(){
            // King captures are not valid unchecked transitions.
            if m.to()==b.king_square(b.turn().other()){continue;}
            let mut c=b;let undo=c.make_move_unchecked(m);
            assert_eq!(c.checkers_bb(),c.attackers_to(c.king_square(c.turn()).0,c.turn().other(),c.occupied()),"{fen} {m}");
            assert_eq!(c.zobrist(),c.zobrist_full(),"{fen} {m}");
            c.unmake_move(m,undo);assert_eq!(c,b);
        }
    }
}

#[cfg(feature="exp-compact80")]
#[test]
fn compact_board_retains_exact_state_in_80_bytes(){
    assert_eq!(core::mem::size_of::<Board>(),80);
    let b=Board::startpos();
    assert_eq!(b.king_square(Color::White),Square(4));
    assert_eq!(b.king_square(Color::Black),Square(60));
    assert_eq!(b.zobrist(),b.zobrist_full());
    assert_eq!(b.to_fen(),"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(Board::empty().king_square(Color::White),Square(0));
    assert_eq!(Board::empty().king_square(Color::Black),Square(0));
    for fen in ["4k3/8/8/8/8/8/8/4K3 w - - 65535 65535",
        "4k3/8/8/8/8/8/8/1R1K3R w BH - 0 1"]{
        let b=parse_fen(fen).unwrap();
        assert_eq!(b.zobrist(),b.zobrist_full());
        assert_eq!(parse_fen(&b.to_fen()).unwrap(),b);
    }
}

#[cfg(feature="exp-compact80-sliders")]
#[test]
fn compact_slider_board_is_80_bytes(){
    assert_eq!(core::mem::size_of::<Board>(),80);
    let b=Board::startpos();
    assert_eq!(b.king_square(Color::White),Square(4));
    assert_eq!(b.king_square(Color::Black),Square(60));
    assert_eq!(b.zobrist(),b.zobrist_full());
    assert_eq!(b.to_fen(),"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(Board::empty().king_square(Color::White),Square(0));
}

#[cfg(feature="exp-cached-packed-king")]
#[test]
fn compact_cached_king_is_88_bytes(){
    assert_eq!(core::mem::size_of::<Board>(),88);
    let b=Board::startpos();
    assert_eq!(b.king_square(Color::White),Square(4));
    assert_eq!(b.king_square(Color::Black),Square(60));
    assert_eq!(b.zobrist(),b.zobrist_full());
    assert_eq!(Board::empty().king_square(Color::White),Square(0));
}

#[cfg(feature="exp-pawn-count-union")]
#[test]
fn pawn_count_union_matches_materialization(){
    for fen in [
        "1r1r3k/2P5/8/8/8/8/8/K7 w - - 0 1",
        "7k/8/8/3n4/2P1P3/8/PP6/K7 w - - 0 1",
        "7k/8/8/8/8/8/1P6/K7 w - - 0 1",
        "k7/8/8/2p1p3/3N4/8/8/7K b - - 0 1",
        "k7/8/8/8/8/8/2p5/1R1R3K b - - 0 1",
    ]{
        let b=parse_fen(fen).unwrap();
        assert_eq!(b.count_legal_moves() as usize,b.legal_moves().len(),"{fen}");
        for m in b.legal_moves(){
            let mut c=b;c.make_move_unchecked(m);
            assert_eq!(c.count_legal_moves() as usize,c.legal_moves().len(),"{fen} {m}");
        }
    }
}

#[cfg(feature="exp-batch-replay")]
#[test]
fn batch_replay_exact_final_state_and_prefixes(){
    fn check(start:Board,moves:&[Move]){
        let mut b=start;
        assert_eq!(start.replayed_unchecked(&[]),start);
        for (i,&m) in moves.iter().enumerate(){
            b.make_move_unchecked(m);
            assert_eq!(start.replayed_unchecked(&moves[..=i]),b,"prefix {}",i+1);
            assert_eq!(start.replayed_hashed_unchecked(&moves[..=i]),b,"hashed prefix {}",i+1);
        }
    }
    let mut total=0;
    for line in include_str!("../benchmarks/competitive/data/lichess-2013-01-first300.uci").lines(){
        let mut b=Board::startpos();let mut moves=Vec::new();
        for token in line.split_ascii_whitespace(){
            let m=b.legal_moves().into_iter().find(|&m|uci(&b,m)==token).unwrap();
            b.make_move_unchecked(m);moves.push(m);
        }
        check(Board::startpos(),&moves);total+=moves.len();
    }
    assert_eq!(total,18954);
    check(Board::startpos(),&[Move::NULL,Move::NULL]);
    for fen in ["4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 1",
        "4k3/8/8/8/8/8/8/1R1K3R w BH - 0 1",
        "r2k3r/8/8/8/8/8/8/R2K3R w HAha - 0 1"]{
        let b=parse_fen(fen).unwrap();
        for m in b.legal_moves(){
            let mut c=b;c.make_move_unchecked(m);
            for n in c.legal_moves(){check(b,&[m,n]);}
        }
    }
}

#[cfg(feature="exp-replay-position")]
#[test]
fn compact_replay_exact_state_every_prefix(){
    use gigachess::ReplayPosition;
    assert_eq!(core::mem::size_of::<ReplayPosition>(),80);
    assert_eq!(core::mem::size_of::<gigachess::ReplayMove>(),4);
    let mut count=0;
    for line in include_str!("../benchmarks/competitive/data/lichess-2013-01-first300.uci").lines(){
        let mut full=Board::startpos();
        let mut wire=ReplayPosition::from_board(&full);let mut prepared=wire;
        for token in line.split_ascii_whitespace(){
            let m=full.legal_moves().into_iter().find(|&m|uci(&full,m)==token).unwrap();
            let p=prepared.prepare_unchecked(m);
            full.make_move_unchecked(m);
            wire.play_unchecked(m);prepared.play_prepared_unchecked(p);
            assert_eq!(wire,prepared);
            assert_eq!(wire.to_board(),full);
            count+=1;
        }
    }
    assert_eq!(count,18954);
    for fen in [
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 1",
        "4k2r/6P1/8/8/8/8/8/4K3 w - - 0 1",
        "7k/8/8/8/8/8/8/2RKR3 w Q - 0 1",
        "7k/8/8/8/8/8/8/3KR3 w K - 0 1",
        "r2k3r/8/8/8/8/8/8/R2K3R w HAha - 0 1",
        "4k3/8/8/8/8/8/8/4K3 b - - 65534 65534"
    ]{
        let b=parse_fen(fen).unwrap();
        let original=ReplayPosition::from_board(&b);assert_eq!(original.to_board(),b);
        for m in b.legal_moves().into_iter().chain(if b.in_check(){None}else{Some(Move::NULL)}){
            let mut full=b;let mut wire=original;let mut prepared=original;
            full.make_move_unchecked(m);
            let p=prepared.prepare_unchecked(m);
            wire.play_unchecked(m);prepared.play_prepared_unchecked(p);
            assert_eq!(wire,prepared);
            assert_eq!(wire.to_board(),full,"{fen} {m}");
        }
    }
}
#[cfg(feature="exp-promotion-word-store")]
#[test]
fn promotion_word_store_order_and_capacity(){
    use gigachess::movegen::{MoveSink,MAX_MOVES};
    for offset in [7i8,8,9,-7,-8,-9]{
        let targets=if offset>0{0x7e00000000000000u64}else{0x7eu64};
        for prefix in 0..=MAX_MOVES-24 {
            let mut a:arrayvec::ArrayVec<Move,MAX_MOVES>=arrayvec::ArrayVec::new();
            for _ in 0..prefix{a.push(Move::NULL);}
            a.push_pawn_promotions_offset(targets,offset);
            let expected:Vec<_>=(0..64u8).filter(|&sq|targets&(1u64<<sq)!=0).flat_map(|sq|{
                let from=(sq as i16-offset as i16) as u8;
                [Role::Knight,Role::Bishop,Role::Rook,Role::Queen].map(move|r|Move::new(Square(from),Square(sq),Some(r)))
            }).collect();
            assert_eq!(&a[prefix..],expected.as_slice());
        }
    }
}
