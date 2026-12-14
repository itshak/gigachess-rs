// SPDX-License-Identifier: MIT
#![cfg(feature = "replay-research")]
use gigachess::{
    fen::parse_fen,
    move_event::{MoveAction, MoveEvent},
    replay::{
        research::{CertificationError, CertifiedMoves},
        Flow,
    },
    Board, Move,
};

fn projected(event: MoveEvent) -> Move {
    match event.action {
        MoveAction::Piece {
            from,
            to,
            castle_rook: Some(_),
            ..
        } => Move::quiet(from, to),
        _ => event.encoded,
    }
}
#[test]
fn certified_event_and_projection_variants() {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/7p/4K3 w - d6 12 40",
        "4k3/8/8/8/8/8/8/R3K2R w KQ - 12 40",
        "4k3/8/8/8/8/8/8/5KR1 w G - 12 40",
        "4k3/8/8/8/8/8/8/2RK4 w C - 12 40",
        "4k3/8/8/8/8/8/8/4K3 b - - 65535 65535",
    ] {
        let start = parse_fen(fen).unwrap();
        for m in start
            .legal_moves()
            .into_iter()
            .chain(std::iter::once(Move::NULL))
        {
            let mut expected = start;
            if expected.play(m).is_err() {
                continue;
            }
            let event = MoveEvent::from_validated(&start, m).unwrap();
            let words = [m.word()];
            let token = CertifiedMoves::certify(&start, &words, true).unwrap();
            let mut count = 0;
            let mut fast = token.replay_fast_events(|b, e, i| {
                count += 1;
                assert_eq!(i, 1);
                assert_eq!(e, event);
                assert_eq!(b.to_fen(), expected.to_fen());
                Flow::Continue
            });
            assert_eq!(count, 1);
            fast.refresh_caches().unwrap();
            assert_eq!(fast.to_board96().unwrap(), expected.to_board96().unwrap());
            let mut minimal = token.replay_fast_events_minimal(|b, e, i| {
                assert_eq!(i, 1);
                assert_eq!(e, event);
                assert_eq!(b.to_fen(), expected.to_fen());
                Flow::Continue
            });
            minimal.refresh_caches().unwrap();
            assert_eq!(
                minimal.to_board96().unwrap(),
                expected.to_board96().unwrap()
            );
            let bytes = m.word().to_le_bytes();
            let validated = gigachess::replay::research::ValidatedReplayStart::new(&start).unwrap();
            let shared = validated.certify_fast(&bytes, true).unwrap();
            let mut planes = shared.replay_fast_events_planes(|post, e, i| {
                assert_eq!(i, 1);
                assert_eq!(e, event);
                assert_eq!(post.to_fen(), expected.to_fen());
                Flow::Continue
            });
            planes.refresh_caches().unwrap();
            assert_eq!(planes.to_board96().unwrap(), expected.to_board96().unwrap());
            for mode in 0..3 {
                let mut count = 0;
                let mut visit = |post: &Board, i| {
                    assert_eq!(i, count);
                    assert_eq!(
                        post.to_fen(),
                        if i == 0 {
                            start.to_fen()
                        } else {
                            expected.to_fen()
                        }
                    );
                    count += 1;
                    Flow::Continue
                };
                let mut b = match mode {
                    0 => shared.replay_positions_reference(&mut visit),
                    1 => shared.replay_positions_minimal::<false, _>(&mut visit),
                    _ => shared.replay_positions_minimal::<true, _>(&mut visit),
                };
                assert_eq!(count, 2);
                b.refresh_caches().unwrap();
                assert_eq!(b.to_board96().unwrap(), expected.to_board96().unwrap());
            }
            let mut narrow = token.replay_fast_projected(|b, p, i| {
                assert_eq!(i, 1);
                assert_eq!(p, projected(event));
                assert_eq!(b.to_fen(), expected.to_fen());
                Flow::Continue
            });
            narrow.refresh_caches().unwrap();
            assert_eq!(narrow.to_board96().unwrap(), expected.to_board96().unwrap());
            assert_eq!(
                token
                    .replay_full(|_, _| Flow::Continue)
                    .to_board96()
                    .unwrap(),
                expected.to_board96().unwrap()
            );
        }
    }
}
#[test]
fn admission_and_early_stop() {
    let start = Board::startpos();
    assert!(matches!(
        CertifiedMoves::certify(&start, &[0], true),
        Err(CertificationError::InvalidMove { ply: 0 })
    ));
    assert!(matches!(
        CertifiedMoves::certify(&start, &[0x5001], true),
        Err(CertificationError::InvalidMove { ply: 0 })
    ));
    assert!(matches!(
        CertifiedMoves::certify(&start, &[0xffff], false),
        Err(CertificationError::NullForbidden { ply: 0 })
    ));
    let checked = parse_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
    assert!(matches!(
        CertifiedMoves::certify(&checked, &[0xffff], true),
        Err(CertificationError::InvalidMove { ply: 0 })
    ));
    let words = [0xffff, 0xffff];
    let token = CertifiedMoves::certify(&start, &words, true).unwrap();
    let mut expected = start;
    expected.play(Move::NULL).unwrap();
    let mut calls = 0;
    let stopped = token.replay_fast_events(|_, _, _| {
        calls += 1;
        Flow::Break
    });
    assert_eq!(calls, 1);
    assert_eq!(stopped.to_fen(), expected.to_fen());
    let mut stale = start;
    stale.play_fast(start.legal_moves()[0]).unwrap();
    assert!(matches!(
        CertifiedMoves::certify(&stale, &[], true),
        Err(CertificationError::InvalidStart(_))
    ));
    let empty = CertifiedMoves::certify(&start, &[], false).unwrap();
    assert_eq!(
        empty
            .replay_fast_events(|_, _, _| panic!("empty callback"))
            .to_board96()
            .unwrap(),
        start.to_board96().unwrap()
    );
}

#[test]
fn borrowed_bytes_exact_identity_and_checked_boundaries() {
    use gigachess::replay::research::CertifiedBytes;
    let start = Board::startpos();
    let m = start.legal_moves()[0];
    let [lo, hi] = m.word().to_le_bytes();
    let backing = [99, lo, hi];
    let bytes = &backing[1..];
    let duplicate = [lo, hi];
    let cert = CertifiedBytes::certify(&start, bytes, false).unwrap();
    assert!(cert.is_same_borrow(bytes));
    assert!(!cert.is_same_borrow(&duplicate));
    assert!(!cert.is_same_borrow(&bytes[..0]));
    assert!(matches!(
        CertifiedBytes::certify(&start, &backing, false),
        Err(CertificationError::TruncatedBytes)
    ));
    assert!(matches!(
        CertifiedBytes::certify(&start, &[0, 0], false),
        Err(CertificationError::InvalidMove { ply: 0 })
    ));
    assert!(matches!(
        CertifiedBytes::certify(&start, &[255, 255], false),
        Err(CertificationError::NullForbidden { ply: 0 })
    ));
    let mut expected = start;
    expected.play(m).unwrap();
    let event = MoveEvent::from_validated(&start, m).unwrap();
    let mut calls = 0;
    let mut actual = cert.replay_fast_events(|b, e, i| {
        assert_eq!(i, 1);
        assert_eq!(b.to_fen(), expected.to_fen());
        assert_eq!(e, event);
        calls += 1;
        Flow::Break
    });
    assert_eq!(calls, 1);
    let mut minimal = cert.replay_fast_events_minimal(|b, e, i| {
        assert_eq!(i, 1);
        assert_eq!(e, event);
        assert_eq!(b.to_fen(), expected.to_fen());
        Flow::Break
    });
    minimal.refresh_caches().unwrap();
    assert_eq!(
        minimal.to_board96().unwrap(),
        expected.to_board96().unwrap()
    );
    actual.refresh_caches().unwrap();
    assert_eq!(actual.to_board96().unwrap(), expected.to_board96().unwrap());
    assert_eq!(
        cert.replay_full(|_, _| Flow::Continue)
            .to_board96()
            .unwrap(),
        expected.to_board96().unwrap()
    );
}

#[test]
fn fast_admission_matches_full_admission_on_all_words() {
    use gigachess::replay::research::CertifiedBytes;
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/7p/4K3 w - d6 12 40",
        "4k3/8/8/8/8/8/8/R3K2R w KQ - 12 40",
        "4k3/8/8/8/8/8/8/5KR1 w G - 12 40",
        "4k3/8/8/8/8/8/8/2RK4 w C - 12 40",
        "4k3/8/8/8/8/8/4r3/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/3R4/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/4K3 b - - 65535 65535",
    ] {
        let start = parse_fen(fen).unwrap();
        for w in 0..=u16::MAX {
            let bytes = w.to_le_bytes();
            for allow_null in [false, true] {
                let a = CertifiedBytes::certify(&start, &bytes, allow_null);
                let b = CertifiedBytes::certify_fast(&start, &bytes, allow_null);
                match (a, b) {
                    (Ok(a), Ok(b)) => {
                        let mut a = a.replay_fast_events_minimal(|_, _, _| Flow::Continue);
                        let mut b = b.replay_fast_events_minimal(|_, _, _| Flow::Continue);
                        a.refresh_caches().unwrap();
                        b.refresh_caches().unwrap();
                        assert_eq!(a.to_board96().unwrap(), b.to_board96().unwrap());
                    }
                    (Err(a), Err(b)) => {
                        assert_eq!(format!("{a:?}"), format!("{b:?}"), "{fen} {w:04x}")
                    }
                    _ => panic!("admission mismatch {fen} {w:04x} {allow_null}"),
                }
            }
        }
    }
}

#[test]
fn fast_admission_multimove_invalid_suffix_and_null() {
    use gigachess::replay::research::CertifiedBytes;
    let start = Board::startpos();
    let mut board = start;
    let mut words = Vec::new();
    let mut rng = 0x419ab25872u64;
    for _ in 0..100 {
        let moves = board.legal_moves();
        if moves.is_empty() {
            break;
        }
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let m = moves[rng as usize % moves.len()];
        board.play(m).unwrap();
        words.push(m.word());
    }
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let cert = CertifiedBytes::certify_fast(&start, &bytes, false).unwrap();
    let mut actual = cert.replay_fast_events_minimal(|_, _, _| Flow::Continue);
    actual.refresh_caches().unwrap();
    assert_eq!(actual.to_board96().unwrap(), board.to_board96().unwrap());
    let mut bad = bytes;
    bad.extend([0, 0]);
    assert!(
        matches!(CertifiedBytes::certify_fast(&start,&bad,false),Err(CertificationError::InvalidMove{ply}) if ply==words.len())
    );
    assert!(CertifiedBytes::certify_fast(&start, &[255, 255, 255, 255], true).is_ok());
    assert!(matches!(
        CertifiedBytes::certify_fast(&start, &[255, 255], false),
        Err(CertificationError::NullForbidden { ply: 0 })
    ));
    assert!(matches!(
        CertifiedBytes::certify_fast(&start, &[0], false),
        Err(CertificationError::TruncatedBytes)
    ));
    let mut stale = start;
    stale.play_fast(start.legal_moves()[0]).unwrap();
    assert!(matches!(
        CertifiedBytes::certify_fast(&stale, &[], false),
        Err(CertificationError::InvalidStart(_))
    ));
}

#[test]
fn shared_start_certificate_layout_identity_and_parity() {
    use gigachess::replay::research::{CertifiedBytes, SharedStartCertifiedBytes};
    let start = Board::startpos();
    let copy = start;
    let m = start.legal_moves()[0];
    let bytes = m.word().to_le_bytes();
    let other = bytes;
    let token = SharedStartCertifiedBytes::certify(&start, &bytes, false).unwrap();
    assert!(token.is_same_borrow(&start, &bytes));
    assert!(!token.is_same_borrow(&copy, &bytes));
    assert!(!token.is_same_borrow(&start, &other));
    assert_eq!(
        std::mem::size_of::<SharedStartCertifiedBytes<'_>>(),
        3 * std::mem::size_of::<usize>()
    );
    assert!(
        std::mem::size_of::<CertifiedBytes<'_>>()
            > std::mem::size_of::<SharedStartCertifiedBytes<'_>>()
    );
    let mut expected = start;
    expected.play(m).unwrap();
    let event = MoveEvent::from_validated(&start, m).unwrap();
    let mut actual = token.replay_fast_events_minimal(|post, e, i| {
        assert_eq!(e, event);
        assert_eq!(i, 1);
        assert_eq!(post.to_fen(), expected.to_fen());
        Flow::Break
    });
    actual.refresh_caches().unwrap();
    assert_eq!(actual.to_board96().unwrap(), expected.to_board96().unwrap());
    assert!(matches!(
        SharedStartCertifiedBytes::certify(&start, &[1], false),
        Err(CertificationError::TruncatedBytes)
    ));
    assert!(matches!(
        SharedStartCertifiedBytes::certify(&start, &[0, 0], false),
        Err(CertificationError::InvalidMove { ply: 0 })
    ));
}

#[test]
fn validated_start_admission_and_position_stop() {
    use gigachess::replay::research::{SharedStartCertifiedBytes, ValidatedReplayStart};
    let start = Board::startpos();
    let m = start.legal_moves()[0];
    let mut stale = start;
    stale.play_fast(m).unwrap();
    assert!(matches!(
        ValidatedReplayStart::new(&stale),
        Err(CertificationError::InvalidStart(_))
    ));
    let proof = ValidatedReplayStart::new(&start).unwrap();
    let bytes = m.word().to_le_bytes();
    let t = proof.certify_fast(&bytes, false).unwrap();
    assert!(t.is_same_borrow(&start, &bytes));
    assert!(SharedStartCertifiedBytes::certify_fast(&start, &bytes, false).is_ok());
    assert!(matches!(
        proof.certify_fast(&[0], false),
        Err(CertificationError::TruncatedBytes)
    ));
    assert!(matches!(
        proof.certify_fast(&[0, 0], false),
        Err(CertificationError::InvalidMove { ply: 0 })
    ));
    assert!(matches!(
        proof.certify_fast(&[255, 255], false),
        Err(CertificationError::NullForbidden { ply: 0 })
    ));
    let mut n = 0;
    let b = t.replay_positions_minimal::<true, _>(|_, i| {
        assert_eq!(i, 0);
        n += 1;
        Flow::Break
    });
    assert_eq!(n, 1);
    assert_eq!(b.to_board96().unwrap(), start.to_board96().unwrap());
}

#[test]
fn checked_prefix_exhaustive_word_and_event_parity() {
    use gigachess::replay::research::replay_checked_prefix;
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/7p/4K3 w - d6 12 40",
        "4k3/8/8/8/8/8/8/R3K2R w KQ - 12 40",
        "4k3/8/8/8/8/8/8/5KR1 w G - 12 40",
        "4k3/8/8/8/8/8/8/2RK4 w C - 12 40",
        "4k3/8/8/8/8/8/4r3/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/3R4/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/4K3 b - - 65535 65535",
    ] {
        let start = parse_fen(fen).unwrap();
        for w in 0..=u16::MAX {
            let m = Move::from_word(w);
            let bytes = w.to_le_bytes();
            for allow_null in [false, true] {
                let mut reference = start;
                let event = MoveEvent::from_validated(&reference, m);
                let valid =
                    (allow_null || !m.is_null()) && event.is_some() && reference.play(m).is_ok();
                let mut calls = 0;
                let actual = replay_checked_prefix(&start, &bytes, allow_null, |b, e, i| {
                    assert!(valid, "illegal callback {fen} {w:04x}");
                    assert_eq!(i, 1);
                    assert_eq!(Some(e), event);
                    assert_eq!(b.to_fen(), reference.to_fen());
                    calls += 1;
                    Flow::Continue
                });
                if valid {
                    let (mut b, n) = actual.unwrap();
                    assert_eq!((n, calls), (1, 1));
                    b.refresh_caches().unwrap();
                    assert_eq!(b.to_board96().unwrap(), reference.to_board96().unwrap());
                } else {
                    assert_eq!(calls, 0);
                    if m.is_null() && !allow_null {
                        assert!(matches!(
                            actual,
                            Err(CertificationError::NullForbidden { ply: 0 })
                        ));
                    } else {
                        assert!(matches!(
                            actual,
                            Err(CertificationError::InvalidMove { ply: 0 })
                        ));
                    }
                }
            }
        }
    }
}

#[test]
fn checked_prefix_early_stop_suffix_and_framing() {
    use gigachess::replay::research::replay_checked_prefix;
    let start = Board::startpos();
    let m = start.legal_moves()[0];
    let [a, b] = m.word().to_le_bytes();
    let bytes = [a, b, 0, 0];
    let mut calls = 0;
    let (mut board, n) = replay_checked_prefix(&start, &bytes, false, |_, _, i| {
        calls += 1;
        assert_eq!(i, 1);
        Flow::Break
    })
    .unwrap();
    assert_eq!((calls, n), (1, 1));
    let mut reference = start;
    reference.play(m).unwrap();
    board.refresh_caches().unwrap();
    assert_eq!(board.to_board96().unwrap(), reference.to_board96().unwrap());
    let mut calls = 0;
    assert!(matches!(
        replay_checked_prefix(&start, &bytes, false, |_, _, _| {
            calls += 1;
            Flow::Continue
        }),
        Err(CertificationError::InvalidMove { ply: 1 })
    ));
    assert_eq!(calls, 1);
    assert!(matches!(
        replay_checked_prefix(&start, &bytes[..3], false, |_, _, _| panic!(
            "odd framing callback"
        )),
        Err(CertificationError::TruncatedBytes)
    ));
    let mut stale = start;
    stale.play_fast(m).unwrap();
    assert!(matches!(
        replay_checked_prefix(&stale, &[], false, |_, _, _| panic!("stale start callback")),
        Err(CertificationError::InvalidStart(_))
    ));
    let (b, n) =
        replay_checked_prefix(&start, &[], false, |_, _, _| panic!("empty callback")).unwrap();
    assert_eq!(n, 0);
    assert_eq!(b.to_board96().unwrap(), start.to_board96().unwrap());
}

#[test]
fn checked_observe_full_validates_suffix_and_distinguishes_cancel() {
    use gigachess::replay::research::{replay_checked_observe_full, CheckedObservationError as E};
    use std::cell::Cell;
    let start = Board::startpos();
    let mut expected = start;
    let mut bytes = Vec::new();
    for i in 0..40 {
        let moves = expected.legal_moves();
        if moves.is_empty() {
            break;
        }
        let m = moves[(i * 13 + 3) % moves.len()];
        bytes.extend_from_slice(&m.word().to_le_bytes());
        expected.play(m).unwrap();
    }
    assert!(bytes.len() > 8);
    fn run<const TAIL: bool>(start: &Board, bytes: &[u8], expected: &Board) {
        let calls = Cell::new(0);
        let polls = Cell::new(0);
        let result = replay_checked_observe_full::<TAIL, _, _, _>(
            start,
            bytes,
            false,
            |_, _, ply| {
                calls.set(calls.get() + 1);
                assert_eq!(ply, 1);
                Ok(Flow::Break)
            },
            || {
                polls.set(polls.get() + 1);
                Ok::<_, &str>(())
            },
        )
        .unwrap();
        assert_eq!(result.observed_plies, 1);
        assert_eq!(result.validated_plies, bytes.len() / 2);
        assert_eq!(calls.get(), 1);
        assert_eq!(polls.get(), bytes.len() / 2 + 1);
        let mut final_board = result.terminal;
        final_board.refresh_caches().unwrap();
        assert_eq!(
            final_board.to_board96().unwrap(),
            expected.to_board96().unwrap()
        );

        let mut corrupt = bytes.to_vec();
        corrupt[4..6].copy_from_slice(&[0, 0]);
        assert!(matches!(
            replay_checked_observe_full::<TAIL, _, _, _>(
                start,
                &corrupt,
                false,
                |_, _, _| Ok(Flow::Break),
                || Ok::<_, &str>(())
            ),
            Err(E::Input(CertificationError::InvalidMove { ply: 2 }))
        ));
        corrupt[4..6].copy_from_slice(&Move::NULL.word().to_le_bytes());
        assert!(matches!(
            replay_checked_observe_full::<TAIL, _, _, _>(
                start,
                &corrupt,
                false,
                |_, _, _| Ok(Flow::Break),
                || Ok::<_, &str>(())
            ),
            Err(E::Input(CertificationError::NullForbidden { ply: 2 }))
        ));
        let p = Cell::new(0);
        assert!(matches!(
            replay_checked_observe_full::<TAIL, _, _, _>(
                start,
                bytes,
                false,
                |_, _, _| Ok(Flow::Break),
                || {
                    p.set(p.get() + 1);
                    if p.get() == 3 {
                        Err("cancel")
                    } else {
                        Ok(())
                    }
                }
            ),
            Err(E::Consumer("cancel"))
        ));
        assert!(matches!(
            replay_checked_observe_full::<TAIL, _, _, _>(
                start,
                bytes,
                false,
                |_, _, _| Err("consumer"),
                || Ok(())
            ),
            Err(E::Consumer("consumer"))
        ));
        assert!(matches!(
            replay_checked_observe_full::<TAIL, _, _, _>(
                start,
                &[0],
                false,
                |_, _, _| panic!("callback"),
                || Err("poll")
            ),
            Err(E::Input(CertificationError::TruncatedBytes))
        ));
        assert!(matches!(
            replay_checked_observe_full::<TAIL, _, _, _>(
                start,
                &[],
                false,
                |_, _, _| panic!("callback"),
                || Err("cancel")
            ),
            Err(E::Consumer("cancel"))
        ));
    }
    run::<false>(&start, &bytes, &expected);
    run::<true>(&start, &bytes, &expected);
}

#[test]
fn checked_observe_full_exhaustive_invalid_suffix_parity() {
    use gigachess::replay::research::{replay_checked_observe_full, CheckedObservationError as E};
    // Each setup enters a legal predecessor with a null move. Test every
    // encoded suffix word including all reserved promotion nibbles, with
    // the observer already stopped. Compare against the full checked oracle.
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1",
        "4k3/P7/8/3pP3/8/8/7p/4K3 b - - 12 40",
        "4k3/8/8/8/8/8/8/5KR1 b G - 12 40",
    ] {
        let start = parse_fen(fen).unwrap();
        let mut predecessor = start;
        predecessor.play(Move::NULL).unwrap();
        for w in 0..=u16::MAX {
            let m = Move::from_word(w);
            let [a, b] = w.to_le_bytes();
            let [c, d] = Move::NULL.word().to_le_bytes();
            let bytes = [c, d, a, b];
            let mut reference = predecessor;
            let valid =
                MoveEvent::from_validated(&reference, m).is_some() && reference.play(m).is_ok();
            let cb = |_: &Board, _: MoveEvent, ply: usize| {
                assert_eq!(ply, 1);
                Ok::<_, ()>(Flow::Break)
            };
            let p = || Ok::<_, ()>(());
            for result in [
                replay_checked_observe_full::<false, _, _, _>(&start, &bytes, true, cb, p),
                replay_checked_observe_full::<true, _, _, _>(&start, &bytes, true, cb, p),
            ] {
                if valid {
                    let r = result.unwrap();
                    assert_eq!((r.observed_plies, r.validated_plies), (1, 2));
                    let mut b = r.terminal;
                    b.refresh_caches().unwrap();
                    assert_eq!(b.to_board96().unwrap(), reference.to_board96().unwrap());
                } else {
                    assert!(matches!(
                        result,
                        Err(E::Input(CertificationError::InvalidMove { ply: 1 }))
                    ));
                }
            }
        }
    }
}

#[test]
fn cancellable_admission_exact_scope_and_error_order() {
    use gigachess::replay::research::{CheckedObservationError as E, ValidatedReplayStart};
    use std::cell::Cell;
    use std::sync::atomic::{AtomicBool, Ordering};
    let start = Board::startpos();
    let proof = ValidatedReplayStart::new(&start).unwrap();
    let mut reference = start;
    let mut bytes = Vec::new();
    for i in 0..30 {
        let moves = reference.legal_moves();
        if moves.is_empty() {
            break;
        }
        let m = moves[(i * 7 + 3) % moves.len()];
        bytes.extend_from_slice(&m.word().to_le_bytes());
        reference.play(m).unwrap();
    }
    assert!(bytes.len() > 8);
    let n = bytes.len() / 2;
    let polls = Cell::new(0);
    let cancelled = AtomicBool::new(false);
    let c = proof
        .certify_fast_with_poll(&bytes, false, || {
            polls.set(polls.get() + 1);
            if cancelled.load(Ordering::Acquire) {
                Err("cancel")
            } else {
                Ok(())
            }
        })
        .unwrap();
    assert_eq!(polls.get(), n + 1);
    assert!(c.is_same_borrow(&start, &bytes));
    let mut b = c.replay_fast_events_planes(|_, _, _| Flow::Continue);
    b.refresh_caches().unwrap();
    assert_eq!(b.to_board96().unwrap(), reference.to_board96().unwrap());

    // Every cancellation boundary, including terminal and empty record.
    for stop in 1..=n + 1 {
        let polls = Cell::new(0);
        let result = proof.certify_fast_with_poll(&bytes, false, || {
            polls.set(polls.get() + 1);
            if polls.get() == stop {
                cancelled.store(true, Ordering::Release);
            }
            if cancelled.load(Ordering::Acquire) {
                Err("cancel")
            } else {
                Ok(())
            }
        });
        assert!(matches!(result, Err(E::Consumer("cancel"))));
        assert_eq!(polls.get(), stop);
        cancelled.store(false, Ordering::Release);
    }
    assert!(matches!(
        proof.certify_fast_with_poll(&[], false, || Err("cancel")),
        Err(E::Consumer("cancel"))
    ));
    assert!(matches!(
        proof.certify_fast_with_poll(&[0], false, || Err("cancel")),
        Err(E::Input(CertificationError::TruncatedBytes))
    ));
    let mut corrupt = bytes.clone();
    corrupt[4..6].copy_from_slice(&[0, 0]);
    assert!(matches!(
        proof.certify_fast_with_poll(&corrupt, false, || Ok::<_, ()>(())),
        Err(E::Input(CertificationError::InvalidMove { ply: 2 }))
    ));
    let polls = Cell::new(0);
    assert!(matches!(
        proof.certify_fast_with_poll(&corrupt, false, || {
            polls.set(polls.get() + 1);
            if polls.get() == 3 {
                Err("cancel")
            } else {
                Ok(())
            }
        }),
        Err(E::Consumer("cancel"))
    ));
    corrupt[4..6].copy_from_slice(&Move::NULL.word().to_le_bytes());
    assert!(matches!(
        proof.certify_fast_with_poll(&corrupt, false, || Ok::<_, ()>(())),
        Err(E::Input(CertificationError::NullForbidden { ply: 2 }))
    ));
    // A copied range must not reuse the original certificate.
    let copy = bytes.clone();
    assert!(!c.is_same_borrow(&start, &copy));
    let other = start;
    assert!(!c.is_same_borrow(&other, &bytes));
}
