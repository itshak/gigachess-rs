// SPDX-License-Identifier: MIT
#![cfg(feature = "replay-foundation")]
use gigachess::{
    fen::parse_fen,
    move_event::MoveEvent,
    replay::foundation::{
        replay_checked_observe_full, replay_checked_prefix, CertificationError, CertifiedBytes,
        CertifiedMoves, CheckedObservationError, SharedStartCertifiedBytes, ValidatedReplayStart,
    },
    Board, Flow, Move, Square,
};

fn quiet(a: &str, b: &str) -> Move {
    Move::quiet(Square::from_alg(a).unwrap(), Square::from_alg(b).unwrap())
}
fn bytes(moves: &[Move]) -> Vec<u8> {
    moves.iter().flat_map(|m| m.word().to_le_bytes()).collect()
}
fn coherent(mut b: Board) -> [u8; 96] {
    b.refresh_caches().unwrap();
    b.to_board96().unwrap()
}
#[test]
fn standard_reference_observations_and_binding() {
    let start = Board::startpos();
    let moves = [
        quiet("e2", "e4"),
        quiet("d7", "d5"),
        quiet("e4", "d5"),
        quiet("g8", "f6"),
    ];
    let data = bytes(&moves);
    let words: Vec<_> = moves.iter().map(|m| m.word()).collect();
    let v = ValidatedReplayStart::new(&start).unwrap();
    let a = CertifiedBytes::certify(&start, &data, false).unwrap();
    let b = CertifiedBytes::certify_fast(&start, &data, false).unwrap();
    let c = v.certify_fast(&data, false).unwrap();
    let d = CertifiedMoves::certify(&start, &words, false).unwrap();
    let separate = SharedStartCertifiedBytes::certify_fast(&start, &data, false).unwrap();
    let copied = data.clone();
    let another = start;
    assert!(a.is_same_borrow(&data));
    assert!(!a.is_same_borrow(&copied));
    assert!(c.is_same_borrow(&start, &data));
    assert!(!c.is_same_borrow(&another, &data));
    assert!(!c.is_same_borrow(&start, &copied));
    let mut reference = start;
    let mut expected = Vec::new();
    for mv in moves {
        let event = MoveEvent::legal(&reference, mv).unwrap();
        reference.play(mv).unwrap();
        expected.push((reference.to_fen(), event));
    }
    macro_rules! verify_events {
        ($c:expr) => {{
            let terminal = $c.replay_fast_events_reference(|board, event, ply| {
                assert_eq!((board.to_fen(), event), expected[ply - 1]);
                Flow::Continue
            });
            assert_eq!(coherent(terminal), reference.to_board96().unwrap());
        }};
    }
    verify_events!(a);
    verify_events!(b);
    verify_events!(c);
    verify_events!(d);
    verify_events!(separate);
    let terminal = c.replay_positions_reference(|board, ply| {
        if ply == 0 {
            assert_eq!(board.to_fen(), start.to_fen());
        } else {
            assert_eq!(board.to_fen(), expected[ply - 1].0);
        }
        Flow::Continue
    });
    assert_eq!(coherent(terminal), reference.to_board96().unwrap());
    assert_eq!(
        a.replay_full(|_, _| Flow::Continue).to_board96().unwrap(),
        reference.to_board96().unwrap()
    );
    assert_eq!(
        d.replay_full(|_, _| Flow::Continue).to_board96().unwrap(),
        reference.to_board96().unwrap()
    );
    let p = c.replay_positions_reference(|_, _| Flow::Break);
    assert_eq!(p.to_board96().unwrap(), start.to_board96().unwrap());
    let (p, n) = replay_checked_prefix(&start, &data, false, |_, _, _| Flow::Break).unwrap();
    assert_eq!(n, 1);
    assert_eq!(p.to_fen(), expected[0].0);
    let mut polls = 0;
    let mut callbacks = 0;
    let full = replay_checked_observe_full(
        &start,
        &data,
        false,
        |_, _, _| {
            callbacks += 1;
            Ok::<_, ()>(Flow::Break)
        },
        || {
            polls += 1;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        (callbacks, polls, full.observed_plies, full.validated_plies),
        (1, 5, 1, 4)
    );
    assert_eq!(coherent(full.terminal), reference.to_board96().unwrap());
}

#[test]
fn framing_null_suffix_and_cancellation_contract() {
    let start = Board::startpos();
    let data = bytes(&[quiet("e2", "e4"), quiet("a1", "a8")]);
    assert!(matches!(
        CertifiedBytes::certify_fast(&start, &data[..3], false),
        Err(CertificationError::TruncatedBytes)
    ));
    assert!(matches!(
        CertifiedBytes::certify(&start, &data, false),
        Err(CertificationError::InvalidMove { ply: 1 })
    ));
    assert!(matches!(
        CertifiedBytes::certify_fast(&start, &data, false),
        Err(CertificationError::InvalidMove { ply: 1 })
    ));
    assert!(replay_checked_prefix(&start, &data, false, |_, _, _| Flow::Break).is_ok());
    assert!(matches!(
        replay_checked_observe_full(
            &start,
            &data,
            false,
            |_, _, _| Ok::<_, ()>(Flow::Break),
            || Ok(())
        ),
        Err(CheckedObservationError::Input(
            CertificationError::InvalidMove { ply: 1 }
        ))
    ));
    let null = bytes(&[Move::NULL]);
    assert!(matches!(
        CertifiedBytes::certify_fast(&start, &null, false),
        Err(CertificationError::NullForbidden { ply: 0 })
    ));
    assert!(CertifiedBytes::certify_fast(&start, &null, true).is_ok());
    for n in 0..=1 {
        let mut polls = 0;
        let result = replay_checked_observe_full(
            &start,
            &null,
            true,
            |_, _, _| Ok(Flow::Continue),
            || {
                let stop = polls == n;
                polls += 1;
                if stop {
                    Err(7)
                } else {
                    Ok(())
                }
            },
        );
        assert!(matches!(result, Err(CheckedObservationError::Consumer(7))));
        assert_eq!(polls, n + 1);
    }
    let mut polls = 0;
    assert!(replay_checked_observe_full(
        &start,
        &[],
        false,
        |_, _, _| -> Result<Flow, ()> { panic!("empty observer") },
        || {
            polls += 1;
            Ok(())
        }
    )
    .is_ok());
    assert_eq!(polls, 1);
}

#[test]
fn exhaustive_single_word_admission_parity() {
    let starts = [
        Board::startpos(),
        parse_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap(),
        parse_fen("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
        parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap(),
        parse_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap(),
    ];
    for start in &starts {
        let v = ValidatedReplayStart::new(start).unwrap();
        for word in 0..=u16::MAX {
            let data = word.to_le_bytes();
            let a = CertifiedBytes::certify(start, &data, true);
            let b = v.certify_fast(&data, true);
            match (a, b) {
                (Ok(a), Ok(b)) => {
                    let x = a.replay_fast_events_reference(|_, _, _| Flow::Continue);
                    let y = b.replay_fast_events_reference(|_, _, _| Flow::Continue);
                    assert_eq!(coherent(x), coherent(y), "{word:04x}");
                }
                (Err(a), Err(b)) => assert_eq!(format!("{a:?}"), format!("{b:?}"), "{word:04x}"),
                _ => panic!("admission difference {word:04x}"),
            }
        }
    }
}
