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
fn checked_planes_exhaustive_word_and_event_parity() {
    use gigachess::replay::research::replay_checked_prefix_planes;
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
                let actual = replay_checked_prefix_planes(&start, &bytes, allow_null, |b, e, i| {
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
fn checked_planes_early_stop_suffix_and_framing() {
    use gigachess::replay::research::replay_checked_prefix_planes;
    let start = Board::startpos();
    let m = start.legal_moves()[0];
    let [a, b] = m.word().to_le_bytes();
    let bytes = [a, b, 0, 0];
    let mut calls = 0;
    let (mut board, n) = replay_checked_prefix_planes(&start, &bytes, false, |_, _, i| {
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
        replay_checked_prefix_planes(&start, &bytes, false, |_, _, _| {
            calls += 1;
            Flow::Continue
        }),
        Err(CertificationError::InvalidMove { ply: 1 })
    ));
    assert_eq!(calls, 1);
    assert!(matches!(
        replay_checked_prefix_planes(&start, &bytes[..3], false, |_, _, _| panic!(
            "odd framing callback"
        )),
        Err(CertificationError::TruncatedBytes)
    ));
    let mut stale = start;
    stale.play_fast(m).unwrap();
    assert!(matches!(
        replay_checked_prefix_planes(&stale, &[], false, |_, _, _| panic!("stale start callback")),
        Err(CertificationError::InvalidStart(_))
    ));
    let (b, n) =
        replay_checked_prefix_planes(&start, &[], false, |_, _, _| panic!("empty callback"))
            .unwrap();
    assert_eq!(n, 0);
    assert_eq!(b.to_board96().unwrap(), start.to_board96().unwrap());
}
