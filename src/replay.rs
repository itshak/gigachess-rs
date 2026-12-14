// High-throughput `moves2` batch replay engine.
//
// Games are stored as slices of 16-bit packed moves (see `crate::moves`).
// `replay_moves2_stream` replays one game, reporting either the final
// Polyglot zobrist hash or the ply at which the first illegal move occurred.
// `replay_moves2_batch` replays many games in parallel on Rayon's global
// work-stealing thread pool (see `openspec/adr/002-parallel-replay-with-rayon.md`
// for the backend decision and benchmark data).
//
// SPDX-License-Identifier: MIT

use crate::board::Board;
use crate::moves::Move;

/// Outcome of replaying one game.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ReplayOutcome {
    /// Final zobrist hash if every move was legal, `None` otherwise.
    pub hash: Option<u64>,
    /// Number of moves successfully played before termination.
    pub moves_played: usize,
}

impl ReplayOutcome {
    /// True when the entire stream was legal.
    #[inline]
    pub fn is_legal(&self) -> bool {
        self.hash.is_some()
    }
}

/// Execution control for replay callbacks.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Flow {
    /// Continue replaying the next move.
    Continue,
    /// Stop replaying moves for this game immediately.
    Break,
}

/// Replays a validated `moves2` stream using full-state unchecked makes.
/// Both incremental Polyglot and cached checkers remain valid at every callback.
///
/// Designed for trusted stores (such as `.bbrb` reference collections or validated `.bbdb` databases)
/// where every word was already verified legal for this exact start position.
/// Do not pass untrusted words; use [`replay_moves2_stream`] instead.
/// Dispatches `Move::NULL` transparently.
/// Invokes `callback(&board, ply)` at ply 0 (initial board) and after each move.
/// If `callback` returns `Flow::Break`, replay terminates early and returns the current board.
pub fn replay_moves2_trusted<F>(start: &Board, moves: &[u16], mut callback: F) -> Board
where
    F: FnMut(&Board, usize) -> Flow,
{
    let mut board = *start;
    if callback(&board, 0) == Flow::Break {
        return board;
    }
    for (i, &word) in moves.iter().enumerate() {
        let mv = Move::from_word(word);
        board.make_move_unchecked(mv);
        if callback(&board, i + 1) == Flow::Break {
            break;
        }
    }
    board
}

/// Replays a single `moves2` stream from the starting position.
pub fn replay_moves2_stream(moves: &[u16]) -> ReplayOutcome {
    replay_moves2_stream_from(&Board::startpos(), moves)
}

/// Replay a checked word slice from a caller-supplied coherent native start.
/// No FEN conversion or allocation. Counts use native slice-index width.
pub fn replay_moves2_stream_from(start: &Board, moves: &[u16]) -> ReplayOutcome {
    let mut board = *start;
    for (ply, &word) in moves.iter().enumerate() {
        let mv = Move::from_word(word);
        if board.play(mv).is_err() {
            return ReplayOutcome {
                hash: None,
                moves_played: ply,
            };
        }
    }
    ReplayOutcome {
        hash: Some(board.zobrist()),
        moves_played: moves.len(),
    }
}

/// Replays a batch of games in parallel on Rayon's global work-stealing
/// thread pool with the parallel feature; sequential otherwise.
///
/// Results are returned in the same order as the input games. Games are
/// distributed individually by Rayon's scheduler, so asymmetric cores
/// (e.g. Apple Silicon P/E cores) cannot strand statically-assigned work
/// (ADR-002: ~1.48M games/s vs ~1.21M for the best static-chunking effort).
pub fn replay_moves2_batch(games: &[&[u16]]) -> Vec<ReplayOutcome> {
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        games
            .par_iter()
            .map(|game| replay_moves2_stream(game))
            .collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        games
            .iter()
            .map(|game| replay_moves2_stream(game))
            .collect()
    }
}

/// Experimental certification for a borrowed immutable moves2 slice.
/// Database snapshot/record identity remains the storage adapter's responsibility.
/// The ordinary release does not expose this research module.
#[cfg(feature = "replay-research")]
pub mod research {
    use super::*;
    use crate::{move_event::MoveEvent, Board96Error};

    #[derive(Debug)]
    pub enum CertificationError {
        InvalidStart(Board96Error),
        TruncatedBytes,
        InvalidMove { ply: usize },
        NullForbidden { ply: usize },
    }

    // Shared checked admission, with no representation or alignment assumptions.
    fn certify_words(
        start: &Board,
        words: impl Iterator<Item = u16>,
        allow_null: bool,
    ) -> Result<(), CertificationError> {
        start
            .to_board96()
            .map_err(CertificationError::InvalidStart)?;
        let mut board = *start;
        for (ply, word) in words.enumerate() {
            let mv = Move::from_word(word);
            if mv.is_null() && !allow_null {
                return Err(CertificationError::NullForbidden { ply });
            }
            if MoveEvent::from_validated(&board, mv).is_none() || board.play(mv).is_err() {
                return Err(CertificationError::InvalidMove { ply });
            }
        }
        Ok(())
    }

    // Experimental alternative admission. The checked fast transition
    // validates geometry and fresh king safety without updating caches.
    // Explicitly retain the event path's prohibition on king capture;
    // permissive input boards may otherwise expose such pseudo-moves.
    fn certify_words_fast(
        start: &Board,
        words: impl Iterator<Item = u16>,
        allow_null: bool,
    ) -> Result<(), CertificationError> {
        start
            .to_board96()
            .map_err(CertificationError::InvalidStart)?;
        certify_words_fast_from_valid_start(start, words, allow_null)
    }

    #[inline(always)]
    fn certify_fast_word(
        board: &mut Board,
        word: u16,
        allow_null: bool,
        ply: usize,
    ) -> Result<(), CertificationError> {
        let mv = Move::from_word(word);
        if mv.is_null() {
            if !allow_null {
                return Err(CertificationError::NullForbidden { ply });
            }
        } else if mv.to() == board.king_square(board.turn().other()) {
            return Err(CertificationError::InvalidMove { ply });
        }
        board
            .play_fast(mv)
            .map(|_| ())
            .map_err(|_| CertificationError::InvalidMove { ply })
    }

    fn certify_words_fast_from_valid_start(
        start: &Board,
        words: impl Iterator<Item = u16>,
        allow_null: bool,
    ) -> Result<(), CertificationError> {
        let mut board = *start;
        for (ply, word) in words.enumerate() {
            certify_fast_word(&mut board, word, allow_null, ply)?;
        }
        Ok(())
    }

    /// Checked prefix replay, without an up-front full-stream certificate.
    /// Start coherence and even byte framing are checked before any callback.
    /// Each emitted event is legal for its exact predecessor board. A Break
    /// leaves the suffix UNVALIDATED; a subsequent error may follow successful
    /// earlier callbacks, so callers must stage any externally visible output.
    /// Returned fast board has stale caches after a move.
    #[inline(always)]
    pub fn replay_checked_prefix<F>(
        start: &Board,
        bytes: &[u8],
        allow_null: bool,
        mut callback: F,
    ) -> Result<(Board, usize), CertificationError>
    where
        F: FnMut(&Board, MoveEvent, usize) -> Flow,
    {
        if bytes.len() % 2 != 0 {
            return Err(CertificationError::TruncatedBytes);
        }
        start
            .to_board96()
            .map_err(CertificationError::InvalidStart)?;
        let mut board = *start;
        let mut observed = 0;
        for (ply, b) in bytes.chunks_exact(2).enumerate() {
            let mv = Move::from_word(u16::from_le_bytes([b[0], b[1]]));
            if mv.is_null() && !allow_null {
                return Err(CertificationError::NullForbidden { ply });
            }
            let event = board
                .checked_fast_event_minimal(mv)
                .map_err(|_| CertificationError::InvalidMove { ply })?;
            observed = ply + 1;
            if callback(&board, event, observed) == Flow::Break {
                break;
            }
        }
        Ok((board, observed))
    }

    /// A whole-record checked scan may stop observing without stopping
    /// validation. Distinguish bad input from a consumer/cancellation error.
    #[derive(Debug)]
    pub enum CheckedObservationError<E> {
        Input(CertificationError),
        Consumer(E),
    }

    /// Full successful validation outcome. The board is the terminal board,
    /// not the board at the last callback. Fast caches are stale after a move.
    pub struct CheckedObservation {
        pub terminal: Board,
        pub observed_plies: usize,
        pub validated_plies: usize,
    }

    /// Fully check an exact borrowed record in one pass.
    ///
    /// A callback returns Break to stop *observing*, not to stop validation.
    /// A consumer error or cancellation aborts immediately. Poll is invoked
    /// before each move and once after the last move (including an empty
    /// record); invalid framing/start is reported first. Callback output is
    /// provisional until this function returns Ok. No initial event at ply 0.
    /// No certificate or cross-snapshot trust is granted.
    ///
    /// The const parameter is research-only: select the minimal checked
    /// kernel with the unused event discarded for the suffix, versus the
    /// established play_fast checked tail with explicit king-capture check.
    #[inline(always)]
    pub fn replay_checked_observe_full<const MINIMAL_TAIL: bool, E, F, P>(
        start: &Board,
        bytes: &[u8],
        allow_null: bool,
        mut observe: F,
        mut poll: P,
    ) -> Result<CheckedObservation, CheckedObservationError<E>>
    where
        F: FnMut(&Board, MoveEvent, usize) -> Result<Flow, E>,
        P: FnMut() -> Result<(), E>,
    {
        use CheckedObservationError::{Consumer, Input};
        if bytes.len() % 2 != 0 {
            return Err(Input(CertificationError::TruncatedBytes));
        }
        start
            .to_board96()
            .map_err(|e| Input(CertificationError::InvalidStart(e)))?;
        let mut board = *start;
        let mut observed = 0;
        let mut words = bytes.chunks_exact(2).enumerate();
        for (ply, b) in words.by_ref() {
            poll().map_err(Consumer)?;
            let mv = Move::from_word(u16::from_le_bytes([b[0], b[1]]));
            if mv.is_null() && !allow_null {
                return Err(Input(CertificationError::NullForbidden { ply }));
            }
            let event = board
                .checked_fast_event_minimal(mv)
                .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
            observed = ply + 1;
            if observe(&board, event, observed).map_err(Consumer)? == Flow::Break {
                break;
            }
        }
        // No per-ply observer-active test or query callbacks in this loop.
        for (ply, b) in words {
            poll().map_err(Consumer)?;
            let mv = Move::from_word(u16::from_le_bytes([b[0], b[1]]));
            if mv.is_null() && !allow_null {
                return Err(Input(CertificationError::NullForbidden { ply }));
            }
            if MINIMAL_TAIL {
                board
                    .checked_fast_event_minimal(mv)
                    .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
            } else {
                if !mv.is_null() && mv.to() == board.king_square(board.turn().other()) {
                    return Err(Input(CertificationError::InvalidMove { ply }));
                }
                board
                    .play_fast(mv)
                    .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
            }
        }
        poll().map_err(Consumer)?;
        Ok(CheckedObservation {
            terminal: board,
            observed_plies: observed,
            validated_plies: bytes.len() / 2,
        })
    }

    /// Research-only certificate for the exact borrowed little-endian bytes.
    /// No allocation, alignment requirement, unchecked construction or conversion
    /// to an owned word vector. Lifetime is bounded by the backing record.
    pub struct CertifiedBytes<'a> {
        start: Board,
        bytes: &'a [u8],
    }

    impl<'a> CertifiedBytes<'a> {
        pub fn certify(
            start: &Board,
            bytes: &'a [u8],
            allow_null: bool,
        ) -> Result<Self, CertificationError> {
            if bytes.len() % 2 != 0 {
                return Err(CertificationError::TruncatedBytes);
            }
            certify_words(
                start,
                bytes
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]])),
                allow_null,
            )?;
            Ok(Self {
                start: *start,
                bytes,
            })
        }

        /// Experimental checked admission without per-ply cache/event work.
        /// Retains exact-byte binding and the same error/null contract.
        pub fn certify_fast(
            start: &Board,
            bytes: &'a [u8],
            allow_null: bool,
        ) -> Result<Self, CertificationError> {
            if bytes.len() % 2 != 0 {
                return Err(CertificationError::TruncatedBytes);
            }
            certify_words_fast(
                start,
                bytes
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]])),
                allow_null,
            )?;
            Ok(Self {
                start: *start,
                bytes,
            })
        }

        /// This checks the precise borrowed range, not merely its address,
        /// length, content hash or a caller-asserted record identifier.
        /// Only use within the lifetime of the original immutable record.
        pub fn is_same_borrow(&self, bytes: &[u8]) -> bool {
            core::ptr::eq(self.bytes, bytes)
        }

        /// Post-transition events; caches deliberately stale, as for CertifiedMoves.
        #[inline(always)]
        pub fn replay_fast_events<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                let event =
                    board.certified_fast_event(Move::from_word(u16::from_le_bytes([b[0], b[1]])));
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        /// Minimal forward kernel over the exact certified byte range.
        #[inline(always)]
        pub fn replay_fast_events_minimal<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                let event =
                    board.certified_fast_event_minimal(Move::from_word(u16::from_le_bytes([
                        b[0], b[1],
                    ])));
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        #[inline(always)]
        pub fn replay_fast_events_reference<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                let mv = Move::from_word(u16::from_le_bytes([b[0], b[1]]));
                let event = MoveEvent::from_validated(&board, mv).expect("certified event");
                board.make_move_fast(mv);
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        #[inline(always)]
        pub fn replay_full<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = self.start;
            if callback(&board, 0) == Flow::Break {
                return board;
            }
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                board.make_move_unchecked(Move::from_word(u16::from_le_bytes([b[0], b[1]])));
                if callback(&board, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }
    }

    /// An immutable start whose full coherence was checked once. Its
    /// private fields and shared borrow prevent mutation during reuse.
    /// No move record is certified until checked admission succeeds.
    pub struct ValidatedReplayStart<'a> {
        start: &'a Board,
    }

    impl<'a> ValidatedReplayStart<'a> {
        pub fn new(start: &'a Board) -> Result<Self, CertificationError> {
            start
                .to_board96()
                .map_err(CertificationError::InvalidStart)?;
            Ok(Self { start })
        }

        /// Bind the exact immutable starting board and byte range, checking
        /// every word; no repeated start validation for standard-start games.
        pub fn certify_fast<'b>(
            &'b self,
            bytes: &'b [u8],
            allow_null: bool,
        ) -> Result<SharedStartCertifiedBytes<'b>, CertificationError> {
            if bytes.len() % 2 != 0 {
                return Err(CertificationError::TruncatedBytes);
            }
            certify_words_fast_from_valid_start(
                self.start,
                bytes
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]])),
                allow_null,
            )?;
            Ok(SharedStartCertifiedBytes {
                start: self.start,
                bytes,
            })
        }
        /// Cancellable admission of the exact borrowed bytes. Poll before each
        /// word and after the last (including empty streams). Odd framing
        /// precedes polling; cancellation/error yields no certificate.
        /// The start was checked by new(). No durable record/snapshot identity
        /// or cross-transaction trust is inferred by this method.
        pub fn certify_fast_with_poll<'b, E, P>(
            &'b self,
            bytes: &'b [u8],
            allow_null: bool,
            mut poll: P,
        ) -> Result<SharedStartCertifiedBytes<'b>, CheckedObservationError<E>>
        where
            P: FnMut() -> Result<(), E>,
        {
            use CheckedObservationError::{Consumer, Input};
            if bytes.len() % 2 != 0 {
                return Err(Input(CertificationError::TruncatedBytes));
            }
            let mut board = *self.start;
            for (ply, b) in bytes.chunks_exact(2).enumerate() {
                poll().map_err(Consumer)?;
                certify_fast_word(
                    &mut board,
                    u16::from_le_bytes([b[0], b[1]]),
                    allow_null,
                    ply,
                )
                .map_err(Input)?;
            }
            poll().map_err(Consumer)?;
            Ok(SharedStartCertifiedBytes {
                start: self.start,
                bytes,
            })
        }
    }

    /// Research-only compact certificate for a shared, immutable starting
    /// board and a borrowed little-endian record. Useful when millions of
    /// standard-start games share one board rather than copying 96 bytes
    /// into every certificate. Both borrows must remain live and immutable.
    pub struct SharedStartCertifiedBytes<'a> {
        start: &'a Board,
        bytes: &'a [u8],
    }

    impl<'a> SharedStartCertifiedBytes<'a> {
        /// The established full checked admission remains the reference.
        /// This constructor does not rely on the experimental fast admission.
        pub fn certify(
            start: &'a Board,
            bytes: &'a [u8],
            allow_null: bool,
        ) -> Result<Self, CertificationError> {
            if bytes.len() % 2 != 0 {
                return Err(CertificationError::TruncatedBytes);
            }
            certify_words(
                start,
                bytes
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]])),
                allow_null,
            )?;
            Ok(Self { start, bytes })
        }

        /// Fast checked admission with repeated per-record start validation;
        /// this is the control for the once-validated shared-start constructor.
        pub fn certify_fast(
            start: &'a Board,
            bytes: &'a [u8],
            allow_null: bool,
        ) -> Result<Self, CertificationError> {
            if bytes.len() % 2 != 0 {
                return Err(CertificationError::TruncatedBytes);
            }
            certify_words_fast(
                start,
                bytes
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes([b[0], b[1]])),
                allow_null,
            )?;
            Ok(Self { start, bytes })
        }

        /// Exact live range and starting-board identity. Not a durable proof
        /// of record identity, snapshot identity, or external authenticity.
        pub fn is_same_borrow(&self, start: &Board, bytes: &[u8]) -> bool {
            core::ptr::eq(self.start, start) && core::ptr::eq(self.bytes, bytes)
        }

        #[inline(always)]
        pub fn replay_fast_events_minimal<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = *self.start;
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                let event =
                    board.certified_fast_event_minimal(Move::from_word(u16::from_le_bytes([
                        b[0], b[1],
                    ])));
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }
        /// Experimental complete event replay with bit-plane role decoding.
        #[inline(always)]
        pub fn replay_fast_events_planes<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = *self.start;
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                let event = board.certified_fast_event_select::<true>(Move::from_word(
                    u16::from_le_bytes([b[0], b[1]]),
                ));
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        /// Post-move positions only; no event or cache coherence demanded.
        /// Explicit ply zero observation is included for all three variants.
        #[inline(always)]
        pub fn replay_positions_reference<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = *self.start;
            if callback(&board, 0) == Flow::Break {
                return board;
            }
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                board.make_move_fast(Move::from_word(u16::from_le_bytes([b[0], b[1]])));
                if callback(&board, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        /// Same position-only contract, specializing the ordinary kernel
        /// so unused event construction can be eliminated by the compiler.
        #[inline(always)]
        pub fn replay_positions_minimal<const PLANES: bool, F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = *self.start;
            if callback(&board, 0) == Flow::Break {
                return board;
            }
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                board.certified_fast_event_select::<PLANES>(Move::from_word(u16::from_le_bytes([
                    b[0], b[1],
                ])));
                if callback(&board, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }
    }

    // No public construction or mutation; the exact start is copied and the
    // exact immutable words remain borrowed for the token's lifetime.
    pub struct CertifiedMoves<'a> {
        start: Board,
        words: &'a [u16],
    }

    impl<'a> CertifiedMoves<'a> {
        pub fn certify(
            start: &Board,
            words: &'a [u16],
            allow_null: bool,
        ) -> Result<Self, CertificationError> {
            certify_words(start, words.iter().copied(), allow_null)?;
            Ok(Self {
                start: *start,
                words,
            })
        }

        /// Full-state replay uses the existing trusted primitive, including
        /// initial ply-0 callback and early termination.
        pub fn replay_full<F>(&self, callback: F) -> Board
        where
            F: FnMut(&Board, usize) -> Flow,
        {
            replay_moves2_trusted(&self.start, self.words, callback)
        }

        /// Measurement control: same certified start/words and post-move
        /// callback as the fused lane, but original separate event resolution.
        #[inline(always)]
        pub fn replay_fast_events_reference<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, &word) in self.words.iter().enumerate() {
                let mv = Move::from_word(word);
                let event = MoveEvent::from_validated(&board, mv).expect("certified event");
                board.make_move_fast(mv);
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        /// Research lane: callback sees post-transition position and event.
        /// No ply-0 event. Hash/checkers are stale in the fast board; use
        /// refresh_caches before handing it to a full-state consumer.
        #[inline(always)]
        pub fn replay_fast_events<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, &word) in self.words.iter().enumerate() {
                let event = board.certified_fast_event(Move::from_word(word));
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        /// Experimental ordinary forward event kernel; same admission,
        /// callback, early-stop and stale-cache contract as replay_fast_events.
        #[inline(always)]
        pub fn replay_fast_events_minimal<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, &word) in self.words.iter().enumerate() {
                let event = board.certified_fast_event_minimal(Move::from_word(word));
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        /// Research lane: same fast transition, narrower observation.
        /// Emits king-destination projection, not canonical moves2.
        /// No ply-0 event; cache contract identical to replay_fast_events.
        #[inline(always)]
        pub fn replay_fast_projected<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, Move, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, &word) in self.words.iter().enumerate() {
                let mv = Move::from_word(word);
                let projected = board.certified_king_destination(mv);
                board.make_move_fast(mv);
                if callback(&board, projected, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push(mv: &mut Vec<u16>, from: &str, to: &str) {
        let f = crate::types::Square::from_alg(from).unwrap();
        let t = crate::types::Square::from_alg(to).unwrap();
        mv.push(Move::new(f, t, None).word());
    }

    #[test]
    fn replay_legal_stream() {
        // 1. e4 e5 2. Nf3
        let mut game = Vec::new();
        push(&mut game, "e2", "e4");
        push(&mut game, "e7", "e5");
        push(&mut game, "g1", "f3");
        let out = replay_moves2_stream(&game);
        assert!(out.is_legal());
        assert_eq!(out.moves_played, 3);
        let mut board = Board::startpos();
        for &w in &game {
            board.play(Move::from_word(w)).unwrap();
        }
        assert_eq!(out.hash, Some(board.zobrist()));
    }

    #[test]
    fn replay_illegal_move_detected() {
        // 1. e4 e5 2. Qh6 (illegal: queen on d1 cannot reach h6)
        let mut game = Vec::new();
        push(&mut game, "e2", "e4");
        push(&mut game, "e7", "e5");
        push(&mut game, "d1", "h6");
        let out = replay_moves2_stream(&game);
        assert!(!out.is_legal());
        assert_eq!(out.moves_played, 2);
    }

    #[test]
    fn batch_preserves_order() {
        let mut games: Vec<Vec<u16>> = Vec::new();
        for n in 0..200u16 {
            let mut g = Vec::new();
            let openings: [(&str, &str); 4] =
                [("e2", "e4"), ("d2", "d4"), ("g1", "f3"), ("c2", "c4")];
            let (f, t) = openings[(n % 4) as usize];
            push(&mut g, f, t);
            games.push(g);
        }
        let refs: Vec<&[u16]> = games.iter().map(|g| g.as_slice()).collect();
        let out = replay_moves2_batch(&refs);
        assert_eq!(out.len(), 200);
        for (i, o) in out.iter().enumerate() {
            let single = replay_moves2_stream(&games[i]);
            assert_eq!(*o, single);
        }
    }

    #[test]
    fn replay_moves2_trusted_parity_with_play() {
        let mut game = Vec::new();
        push(&mut game, "e2", "e4");
        push(&mut game, "e7", "e5");
        push(&mut game, "g1", "f3");
        push(&mut game, "b8", "c6");
        push(&mut game, "f1", "b5");
        game.push(Move::NULL.word()); // pass
        game.push(Move::NULL.word()); // reply pass
        push(&mut game, "a7", "a6");

        let mut checked_hashes = Vec::new();
        let mut b_checked = Board::startpos();
        checked_hashes.push(b_checked.zobrist());
        for &w in &game {
            b_checked.play(Move::from_word(w)).unwrap();
            checked_hashes.push(b_checked.zobrist());
        }

        let mut trusted_hashes = Vec::new();
        let final_board = replay_moves2_trusted(&Board::startpos(), &game, |b, _ply| {
            trusted_hashes.push(b.zobrist());
            Flow::Continue
        });

        assert_eq!(trusted_hashes, checked_hashes);
        assert_eq!(final_board.zobrist(), b_checked.zobrist());
    }

    #[test]
    fn replay_moves2_trusted_early_break() {
        let mut game = Vec::new();
        push(&mut game, "e2", "e4");
        push(&mut game, "e7", "e5");
        push(&mut game, "g1", "f3");

        let mut count = 0;
        let final_board = replay_moves2_trusted(&Board::startpos(), &game, |_b, ply| {
            count += 1;
            if ply == 1 {
                Flow::Break
            } else {
                Flow::Continue
            }
        });

        assert_eq!(count, 2); // ply 0 and ply 1
        let mut expected = Board::startpos();
        expected.play(Move::from_word(game[0])).unwrap();
        assert_eq!(final_board.zobrist(), expected.zobrist());
    }
}
