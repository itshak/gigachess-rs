// SPDX-License-Identifier: MIT
use gigachess::{
    fen::parse_fen_with_variant,
    move_event::MoveEvent,
    replay::{
        research::{
            replay_checked_observe_full, replay_checked_prefix, CertificationError,
            CheckedObservationError, ValidatedReplayStart,
        },
        Flow,
    },
    Board, Color, Move, Role, Variant,
};
use std::sync::atomic::{AtomicBool, Ordering};
fn same_logical(a: &Board, b: &Board) {
    for c in [Color::White, Color::Black] {
        for r in [
            Role::Pawn,
            Role::Knight,
            Role::Bishop,
            Role::Rook,
            Role::Queen,
            Role::King,
        ] {
            assert_eq!(a.piece_bb(c, r), b.piece_bb(c, r));
        }
    }
    assert_eq!(a.turn(), b.turn());
    assert_eq!(a.castling_rights(), b.castling_rights());
    for bit in 0..4 {
        if a.castling_rights() & (1 << bit) != 0 {
            assert_eq!(a.castling_rook_square(bit), b.castling_rook_square(bit));
        }
    }
    assert_eq!(a.en_passant(), b.en_passant());
    assert_eq!(a.halfmove_clock(), b.halfmove_clock());
    assert_eq!(a.fullmove_number(), b.fullmove_number());
    assert_eq!(a.is_chess960(), b.is_chess960());
}
fn coherent(mut b: Board) -> [u8; 96] {
    b.refresh_caches().unwrap();
    b.to_board96().unwrap()
}
fn check(start: Board, words: &[u16], oracle: &[Board]) {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut reference = start;
    let mut states = vec![coherent(start)];
    let mut events = Vec::new();
    for (i, &w) in words.iter().enumerate() {
        let m = Move::from_word(w);
        events.push(MoveEvent::from_validated(&reference, m).unwrap());
        reference.play(m).unwrap();
        same_logical(&reference, &oracle[i]);
        states.push(coherent(reference));
    }
    let proof = ValidatedReplayStart::new(&start).unwrap();
    let cert = proof.certify_fast(&bytes, true).unwrap();
    let observed = std::cell::Cell::new(0);
    let mut cb = |b: &Board, e: MoveEvent, i: usize| {
        assert_eq!(i, observed.get() + 1);
        observed.set(i);
        assert_eq!(e, events[i - 1]);
        same_logical(b, &oracle[i - 1]);
        assert_eq!(coherent(*b), states[i]);
        Flow::Continue
    };
    let end = cert.replay_fast_events_planes(&mut cb);
    assert_eq!(observed.get(), words.len());
    assert_eq!(coherent(end), *states.last().unwrap());
    observed.set(0);
    let (end, n) = replay_checked_prefix(&start, &bytes, true, &mut cb).unwrap();
    assert_eq!(n, words.len());
    assert_eq!(observed.get(), n);
    assert_eq!(coherent(end), *states.last().unwrap());
    let stop = (words.len() / 3).max(1);
    let mut pos_count = 0;
    let end = cert.replay_positions_minimal::<true, _>(|b, i| {
        assert_eq!(i, pos_count);
        pos_count += 1;
        assert_eq!(coherent(*b), states[i]);
        if i == stop {
            Flow::Break
        } else {
            Flow::Continue
        }
    });
    assert_eq!(pos_count, stop + 1);
    assert_eq!(coherent(end), states[stop]);
    for tail in [false, true] {
        let cancel = AtomicBool::new(false);
        let mut count = 0;
        let mut observe = |b: &Board, e: MoveEvent, i: usize| {
            count += 1;
            assert_eq!(e, events[i - 1]);
            assert_eq!(coherent(*b), states[i]);
            Ok::<_, &str>(if i == stop {
                Flow::Break
            } else {
                Flow::Continue
            })
        };
        let poll = || {
            if cancel.load(Ordering::Acquire) {
                Err("cancel")
            } else {
                Ok(())
            }
        };
        let result = if tail {
            replay_checked_observe_full::<true, _, _, _>(&start, &bytes, true, &mut observe, poll)
        } else {
            replay_checked_observe_full::<false, _, _, _>(&start, &bytes, true, &mut observe, poll)
        }
        .unwrap();
        assert_eq!(
            (result.observed_plies, result.validated_plies, count),
            (stop, words.len(), stop)
        );
        assert_eq!(coherent(result.terminal), *states.last().unwrap());
        let mut seen = 0;
        let mut cb = |_: &Board, _: MoveEvent, i: usize| {
            seen += 1;
            if i == stop {
                cancel.store(true, Ordering::Release);
                Ok(Flow::Break)
            } else {
                Ok(Flow::Continue)
            }
        };
        let result = if tail {
            replay_checked_observe_full::<true, _, _, _>(&start, &bytes, true, &mut cb, poll)
        } else {
            replay_checked_observe_full::<false, _, _, _>(&start, &bytes, true, &mut cb, poll)
        };
        assert!(matches!(
            result,
            Err(CheckedObservationError::Consumer("cancel"))
        ));
        assert_eq!(seen, stop);
        cancel.store(false, Ordering::Release);
        let mut bad = bytes.clone();
        bad.extend_from_slice(&[0, 0]);
        let cb = |_: &Board, _: MoveEvent, _: usize| Ok(Flow::Break);
        let result = if tail {
            replay_checked_observe_full::<true, _, _, _>(&start, &bad, true, cb, poll)
        } else {
            replay_checked_observe_full::<false, _, _, _>(&start, &bad, true, cb, poll)
        };
        assert!(
            matches!(result,Err(CheckedObservationError::Input(CertificationError::InvalidMove{ply})) if ply==words.len())
        );
    }
}
fn main() {
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut start = None;
    let mut words = Vec::new();
    let mut oracle = Vec::new();
    let mut variant = Variant::Standard;
    let mut games = 0;
    let mut plies = 0;
    for line in input.lines() {
        let mut f = line.splitn(3, '\t');
        let tag = f.next().unwrap();
        let n = f.next().unwrap();
        let fen = f.next().unwrap();
        if tag == "G" {
            if let Some(b) = start.take() {
                assert!(!words.is_empty());
                check(b, &words, &oracle);
                games += 1;
                plies += words.len();
                words.clear();
                oracle.clear();
            }
            variant = if n == "1" {
                Variant::Chess960
            } else {
                Variant::Standard
            };
            start = Some(parse_fen_with_variant(fen, variant).unwrap());
        } else {
            assert_eq!(tag, "M");
            words.push(n.parse::<u16>().unwrap());
            oracle.push(parse_fen_with_variant(fen, variant).unwrap());
        }
    }
    if let Some(b) = start {
        assert!(!words.is_empty());
        check(b, &words, &oracle);
        games += 1;
        plies += words.len();
    }
    assert!(games >= 1100 && plies >= 60000);
    println!("games={games} plies={plies} all lanes, suffix errors and atomic cancellation passed");
}
