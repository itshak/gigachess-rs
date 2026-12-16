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

/// Borrowed checked admission and reference replay.
#[cfg(feature = "replay-foundation")]
pub mod foundation {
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
            // Full checked play already validates mover, packed promotion,
            // own destinations, castling rights and EP geometry. On an
            // admitted start and its legal successors, only the explicit
            // enemy-king rejection is additional to play's contract.
            if (!mv.is_null() && mv.to() == board.king_square(board.turn().other()))
                || board.play(mv).is_err()
            {
                return Err(CertificationError::InvalidMove { ply });
            }
        }
        Ok(())
    }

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

    fn certify_words_fast_from_valid_start(
        start: &Board,
        words: impl Iterator<Item = u16>,
        allow_null: bool,
    ) -> Result<(), CertificationError> {
        let mut board = *start;
        for (ply, word) in words.enumerate() {
            let mv = Move::from_word(word);
            if mv.is_null() {
                if !allow_null {
                    return Err(CertificationError::NullForbidden { ply });
                }
            } else if mv.to() == board.king_square(board.turn().other()) {
                return Err(CertificationError::InvalidMove { ply });
            }
            if board.play_fast(mv).is_err() {
                return Err(CertificationError::InvalidMove { ply });
            }
        }
        Ok(())
    }

    fn certify_words_independent_from_valid_start(
        start: &Board, words: impl Iterator<Item=u16>, allow_null: bool,
    ) -> Result<(), CertificationError> {
        let mut board = *start;
        let mut directory=board.independent_role_directory();
        for (ply, word) in words.enumerate() {
            let mv = Move::from_word(word);
            if mv.is_null() && !allow_null {
                return Err(CertificationError::NullForbidden { ply });
            }
            board.independent_checked_directory::<false>(mv,&mut directory)
                .map_err(|_| CertificationError::InvalidMove { ply })?;
        }
        Ok(())
    }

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

    pub struct CertifiedBytes<'a> {
        start: Board,
        bytes: &'a [u8],
    }

    impl<'a> CertifiedBytes<'a> {
        /// Validate the complete immutable byte range, including the start.
        /// This admission exposes no intermediate state or cache.
        pub fn certify_checked(start: &Board, bytes: &'a [u8], allow_null: bool)
            -> Result<Self, CertificationError>
        {
            if bytes.len() % 2 != 0 { return Err(CertificationError::TruncatedBytes); }
            start.to_board96().map_err(CertificationError::InvalidStart)?;
            certify_words_independent_from_valid_start(start,
                bytes.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])), allow_null)?;
            Ok(Self { start: *start, bytes })
        }


        /// Cache-limited positions; initial position is observed at ply zero.
        #[inline(always)]
        pub fn replay_positions_independent<F>(&self, mut callback: F) -> Board
        where F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = self.start;
            if callback(&board, 0) == Flow::Break { return board; }
            for (i, word) in self.bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).enumerate() {
                board.independent_forward::<false>(Move::from_word(word));
                if callback(&board, i + 1) == Flow::Break { break; }
            }
            board
        }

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
        pub fn replay_fast_events_independent<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                let mv = Move::from_word(u16::from_le_bytes([b[0], b[1]]));
                let event = board.independent_forward::<true>(mv).expect("event enabled");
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

    pub struct ValidatedReplayStart<'a> {
        start: &'a Board,
    }

    /// Optional reusable role directory for one exact immutable validated start.
    pub struct PreparedReplayDirectory<'a> {
        start: &'a Board,
        directory: [crate::Role;64],
    }

    impl<'a> ValidatedReplayStart<'a> {
        pub fn prepare_directory(&self)->PreparedReplayDirectory<'_>{
            PreparedReplayDirectory{start:self.start,directory:self.start.independent_role_directory()}
        }

        pub fn certify_independent<'b>(
            &'b self, bytes: &'b [u8], allow_null: bool,
        ) -> Result<SharedStartCertifiedBytes<'b>, CertificationError> {
            if bytes.len() % 2 != 0 { return Err(CertificationError::TruncatedBytes); }
            certify_words_independent_from_valid_start(self.start,
                bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0],b[1]])), allow_null)?;
            Ok(SharedStartCertifiedBytes { start: self.start, bytes })
        }

        pub fn certify_words_independent<'b>(
            &'b self, words: &'b [u16], allow_null: bool,
        ) -> Result<SharedStartCertifiedWords<'b>, CertificationError> {
            certify_words_independent_from_valid_start(self.start, words.iter().copied(), allow_null)?;
            Ok(SharedStartCertifiedWords { start: self.start, words })
        }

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
    }

    impl<'a> ValidatedReplayStart<'a> {
        /// Validate an exact immutable word stream against the previously checked start.
        pub fn certify_words_fast<'b>(
            &'b self, words: &'b [u16], allow_null: bool,
        ) -> Result<SharedStartCertifiedWords<'b>, CertificationError> {
            certify_words_fast_from_valid_start(self.start, words.iter().copied(), allow_null)?;
            Ok(SharedStartCertifiedWords { start: self.start, words })
        }
    }

    pub struct SharedStartCertifiedWords<'a> {
        start: &'a Board,
        words: &'a [u16],
    }

    impl<'a> SharedStartCertifiedWords<'a> {
        #[inline(always)]
        pub fn replay_fast_events_prepared_directory<F>(
            &self, prepared:&PreparedReplayDirectory<'_>, mut callback:F
        )->Option<Board>
        where F:FnMut(&Board,MoveEvent,usize)->Flow {
            if !core::ptr::eq(self.start,prepared.start) {return None;}
            let mut board=*self.start;
            let mut directory=prepared.directory;
            for (i,&word) in self.words.iter().enumerate(){
                let mv=Move::from_word(word);
                let event=board.independent_directory_forward::<true>(mv,&mut directory).expect("event enabled");
                if callback(&board,event,i+1)==Flow::Break{break;}
            }
            Some(board)
        }
        
        #[inline(always)]
        pub fn replay_positions_prepared_directory<F>(
            &self, prepared:&PreparedReplayDirectory<'_>, mut callback:F
        )->Option<Board>
        where F:FnMut(&Board,usize)->Flow {
            if !core::ptr::eq(self.start,prepared.start) {return None;}
            let mut board=*self.start;
            if callback(&board,0)==Flow::Break{return Some(board);}
            let mut directory=prepared.directory;
            for (i,&word) in self.words.iter().enumerate(){
                let mv=Move::from_word(word);
                board.independent_directory_forward::<false>(mv,&mut directory);
                if callback(&board,i+1)==Flow::Break{break;}
            }
            Some(board)
        }
        
        #[inline(always)]
        pub fn replay_fast_events_directory<F>(&self, mut callback:F)->Board
        where F:FnMut(&Board,MoveEvent,usize)->Flow {
            let mut board=*self.start;
            let mut directory=board.independent_role_directory();
            for (i,&word) in self.words.iter().enumerate(){
                let mv=Move::from_word(word);
                let event=board.independent_directory_forward::<true>(mv,&mut directory).expect("event enabled");
                if callback(&board,event,i+1)==Flow::Break{break;}
            }
            board
        }

        #[inline(always)]
        pub fn replay_positions_directory<F>(&self,mut callback:F)->Board
        where F:FnMut(&Board,usize)->Flow{
            let mut board=*self.start;
            if callback(&board,0)==Flow::Break{return board;}
            let mut directory=board.independent_role_directory();
            for (i,&word) in self.words.iter().enumerate(){
                let mv=Move::from_word(word);
                board.independent_directory_forward::<false>(mv,&mut directory);
                if callback(&board,i+1)==Flow::Break{break;}
            }
            board
        }


        pub fn is_same_borrow(&self, start: &Board, words: &[u16]) -> bool {
            core::ptr::eq(self.start, start) && core::ptr::eq(self.words, words)
        }

        #[inline(always)]
        pub fn replay_fast_events_independent<F>(&self, mut callback: F) -> Board
        where F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = *self.start;
            for (i, &word) in self.words.iter().enumerate() {
                let event = board.independent_forward::<true>(Move::from_word(word))
                    .expect("event enabled");
                if callback(&board, event, i + 1) == Flow::Break { break; }
            }
            board
        }

        #[inline(always)]
        pub fn replay_positions_independent<F>(&self, mut callback: F) -> Board
        where F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = *self.start;
            if callback(&board, 0) == Flow::Break { return board; }
            for (i, &word) in self.words.iter().enumerate() {
                board.independent_forward::<false>(Move::from_word(word));
                if callback(&board, i + 1) == Flow::Break { break; }
            }
            board
        }

        #[inline(always)]
        pub fn replay_full<F>(&self, callback: F) -> Board
        where F: FnMut(&Board, usize) -> Flow,
        {
            replay_moves2_trusted(self.start, self.words, callback)
        }
    }

    pub struct SharedStartCertifiedBytes<'a> {
        start: &'a Board,
        bytes: &'a [u8],
    }

    impl<'a> SharedStartCertifiedBytes<'a> {
        /// Validate the complete immutable byte range, including the start.
        /// This admission exposes no intermediate state or cache.
        pub fn certify_checked(start: &'a Board, bytes: &'a [u8], allow_null: bool)
            -> Result<Self, CertificationError>
        {
            if bytes.len() % 2 != 0 { return Err(CertificationError::TruncatedBytes); }
            start.to_board96().map_err(CertificationError::InvalidStart)?;
            certify_words_independent_from_valid_start(start,
                bytes.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])), allow_null)?;
            Ok(Self { start: start, bytes })
        }

        /// Full cache-coherent observation of the exact certified byte stream.
        #[inline(always)]
        pub fn replay_full<F>(&self, mut callback: F) -> Board
        where F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = *self.start;
            if callback(&board, 0) == Flow::Break { return board; }
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                board.make_move_unchecked(Move::from_word(u16::from_le_bytes([b[0], b[1]])));
                if callback(&board, i + 1) == Flow::Break { break; }
            }
            board
        }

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

        /// Observe each validated move with the published fast transition.
        #[inline(always)]
        pub fn replay_fast_events_reference<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = *self.start;
            for (index, bytes) in self.bytes.chunks_exact(2).enumerate() {
                let mv = Move::from_word(u16::from_le_bytes([bytes[0], bytes[1]]));
                let event = board.certified_special_event_reference(mv);
                if callback(&board, event, index + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

        #[inline(always)]
        pub fn replay_fast_events_prepared_directory<F>(
            &self, prepared:&PreparedReplayDirectory<'_>, mut callback:F
        )->Option<Board>
        where F:FnMut(&Board,MoveEvent,usize)->Flow {
            if !core::ptr::eq(self.start,prepared.start) {return None;}
            let mut board=*self.start;
            let mut directory=prepared.directory;
            for (i,b) in self.bytes.chunks_exact(2).enumerate(){
                let mv=Move::from_word(u16::from_le_bytes([b[0],b[1]]));
                let event=board.independent_directory_forward::<true>(mv,&mut directory).expect("event enabled");
                if callback(&board,event,i+1)==Flow::Break{break;}
            }
            Some(board)
        }
        
        #[inline(always)]
        pub fn replay_positions_prepared_directory<F>(
            &self, prepared:&PreparedReplayDirectory<'_>, mut callback:F
        )->Option<Board>
        where F:FnMut(&Board,usize)->Flow {
            if !core::ptr::eq(self.start,prepared.start) {return None;}
            let mut board=*self.start;
            if callback(&board,0)==Flow::Break{return Some(board);}
            let mut directory=prepared.directory;
            for (i,b) in self.bytes.chunks_exact(2).enumerate(){
                let mv=Move::from_word(u16::from_le_bytes([b[0],b[1]]));
                board.independent_directory_forward::<false>(mv,&mut directory);
                if callback(&board,i+1)==Flow::Break{break;}
            }
            Some(board)
        }
        
        #[inline(always)]
        pub fn replay_fast_events_directory<F>(&self, mut callback:F)->Board
        where F:FnMut(&Board,MoveEvent,usize)->Flow {
            let mut board=*self.start;
            let mut directory=board.independent_role_directory();
            for (i,b) in self.bytes.chunks_exact(2).enumerate(){
                let mv=Move::from_word(u16::from_le_bytes([b[0],b[1]]));
                let event=board.independent_directory_forward::<true>(mv,&mut directory).expect("event enabled");
                if callback(&board,event,i+1)==Flow::Break{break;}
            }
            board
        }

        #[inline(always)]
        pub fn replay_positions_directory<F>(&self,mut callback:F)->Board
        where F:FnMut(&Board,usize)->Flow{
            let mut board=*self.start;
            if callback(&board,0)==Flow::Break{return board;}
            let mut directory=board.independent_role_directory();
            for (i,b) in self.bytes.chunks_exact(2).enumerate(){
                let mv=Move::from_word(u16::from_le_bytes([b[0],b[1]]));
                board.independent_directory_forward::<false>(mv,&mut directory);
                if callback(&board,i+1)==Flow::Break{break;}
            }
            board
        }

        #[inline(always)]
        pub fn replay_fast_events_independent<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = *self.start;
            for (index, bytes) in self.bytes.chunks_exact(2).enumerate() {
                let mv = Move::from_word(u16::from_le_bytes([bytes[0], bytes[1]]));
                let event = board.independent_forward::<true>(mv).expect("event enabled");
                if callback(&board, event, index + 1) == Flow::Break {
                    break;
                }
            }
            board
        }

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

        #[inline(always)]
        pub fn replay_positions_independent<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = *self.start;
            if callback(&board, 0) == Flow::Break {
                return board;
            }
            for (i, b) in self.bytes.chunks_exact(2).enumerate() {
                board.independent_forward::<false>(Move::from_word(u16::from_le_bytes([b[0], b[1]])));
                if callback(&board, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }
    }

    pub struct CertifiedMoves<'a> {
        start: Board,
        words: &'a [u16],
    }

    impl<'a> CertifiedMoves<'a> {
        /// Validate the complete immutable word stream using the checked
        /// forward transition, retaining a copied start. No final board
        /// or cache is exposed during admission.
        pub fn certify_checked(start: &Board, words: &'a [u16], allow_null: bool)
            -> Result<Self, CertificationError>
        {
            start.to_board96().map_err(CertificationError::InvalidStart)?;
            certify_words_independent_from_valid_start(start, words.iter().copied(), allow_null)?;
            Ok(Self { start: *start, words })
        }


        /// Cache-limited positions; initial position is observed at ply zero.
        #[inline(always)]
        pub fn replay_positions_independent<F>(&self, mut callback: F) -> Board
        where F: FnMut(&Board, usize) -> Flow,
        {
            let mut board = self.start;
            if callback(&board, 0) == Flow::Break { return board; }
            for (i, word) in self.words.iter().copied().enumerate() {
                board.independent_forward::<false>(Move::from_word(word));
                if callback(&board, i + 1) == Flow::Break { break; }
            }
            board
        }

        pub fn certify_fast(start: &Board, words: &'a [u16], allow_null: bool)
            -> Result<Self, CertificationError>
        {
            certify_words_fast(start, words.iter().copied(), allow_null)?;
            Ok(Self { start: *start, words })
        }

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
        #[inline(always)]
        pub fn replay_full<F>(&self, callback: F) -> Board
        where
            F: FnMut(&Board, usize) -> Flow,
        {
            replay_moves2_trusted(&self.start, self.words, callback)
        }

        /// Post-move event observation using the published separate operations.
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

        #[inline(always)]
        pub fn replay_fast_events_independent<F>(&self, mut callback: F) -> Board
        where
            F: FnMut(&Board, MoveEvent, usize) -> Flow,
        {
            let mut board = self.start;
            for (i, &word) in self.words.iter().enumerate() {
                let mv = Move::from_word(word);
                let event = board.independent_forward::<true>(mv).expect("event enabled");
                if callback(&board, event, i + 1) == Flow::Break {
                    break;
                }
            }
            board
        }
    }

    /// Validate and observe the requested prefix using the established
    /// checked fast transition and separately resolved event facts.
    /// A stop does not validate the suffix.
    #[inline(always)]
    pub fn replay_checked_prefix<F>(
        start: &Board,
        bytes: &[u8],
        allow_null: bool,
        mut observe: F,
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
        let mut count = 0;
        for chunk in bytes.chunks_exact(2) {
            let mv = Move::from_word(u16::from_le_bytes([chunk[0], chunk[1]]));
            if mv.is_null() && !allow_null {
                return Err(CertificationError::NullForbidden { ply: count });
            }
            let event = board
                .checked_special_event(mv)
                .map_err(|_| CertificationError::InvalidMove { ply: count })?;
            count += 1;
            if observe(&board, event, count) == Flow::Break {
                return Ok((board, count));
            }
        }
        Ok((board, count))
    }

    #[inline(always)]
    pub fn replay_checked_prefix_independent<F>(
        start: &Board,
        bytes: &[u8],
        allow_null: bool,
        mut observe: F,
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
        let mut count = 0;
        for chunk in bytes.chunks_exact(2) {
            let mv = Move::from_word(u16::from_le_bytes([chunk[0], chunk[1]]));
            if mv.is_null() && !allow_null {
                return Err(CertificationError::NullForbidden { ply: count });
            }
            let event = board
                .independent_checked_event(mv)
                .map_err(|_| CertificationError::InvalidMove { ply: count })?;
            count += 1;
            if observe(&board, event, count) == Flow::Break {
                return Ok((board, count));
            }
        }
        Ok((board, count))
    }

    /// Reference whole-record observer. A stop suppresses subsequent
    /// callbacks; all remaining moves are still checked. Poll once before
    /// each move and after the record. Output is provisional until success.
    #[inline(always)]
    pub fn replay_checked_observe_full<E, F, P>(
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
        let mut observed_plies = 0;
        let mut observing = true;
        for (ply, chunk) in bytes.chunks_exact(2).enumerate() {
            poll().map_err(Consumer)?;
            let mv = Move::from_word(u16::from_le_bytes([chunk[0], chunk[1]]));
            if mv.is_null() && !allow_null {
                return Err(Input(CertificationError::NullForbidden { ply }));
            }
            if observing {
                let event = board
                    .checked_special_event(mv)
                    .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
                observed_plies = ply + 1;
                observing =
                    observe(&board, event, observed_plies).map_err(Consumer)? == Flow::Continue;
            } else {
                // Checked validation only, using the admitted fast-admission rule.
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
            observed_plies,
            validated_plies: bytes.len() / 2,
        })
    }

    #[inline(always)]
    pub fn replay_checked_observe_full_independent<E, F, P>(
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
        // Admission needs the exact same full Board96 validation, not
        // the serialized 96-byte payload. Keep validation before polling.
        start
            .validate_board96(true)
            .map_err(|e| Input(CertificationError::InvalidStart(e)))?;
        let mut board = *start;
        let mut observed_plies = 0;
        let mut observing = true;
        let mut chunks = bytes.chunks_exact(2).enumerate();
        // Execute the first transition without preparing a directory. A
        // cancelled or single-move record never pays directory setup.
        if let Some((ply, chunk)) = chunks.next() {
            poll().map_err(Consumer)?;
            let mv = Move::from_word(u16::from_le_bytes([chunk[0], chunk[1]]));
            if mv.is_null() && !allow_null {
                return Err(Input(CertificationError::NullForbidden { ply }));
            }
            let event = board.independent_checked_event(mv)
                .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
            observed_plies = 1;
            observing = observe(&board, event, 1).map_err(Consumer)? == Flow::Continue;
        }
        // Poll the second boundary before paying setup, too. Keep the
        // subsequent loop unchanged except for that already-completed poll.
        poll().map_err(Consumer)?;
        if chunks.len() == 0 {
            return Ok(CheckedObservation {
                terminal: board, observed_plies, validated_plies: bytes.len() / 2,
            });
        }
        let mut directory = board.independent_role_directory();
        for (ply, chunk) in chunks {
            if ply != 1 { poll().map_err(Consumer)?; }
            let mv = Move::from_word(u16::from_le_bytes([chunk[0], chunk[1]]));
            if mv.is_null() && !allow_null {
                return Err(Input(CertificationError::NullForbidden { ply }));
            }
            if observing {
                let event = board
                    .independent_checked_directory::<true>(mv,&mut directory)
                .map(|e|e.expect("event enabled"))
                    .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
                observed_plies = ply + 1;
                observing =
                    observe(&board, event, observed_plies).map_err(Consumer)? == Flow::Continue;
            } else {
                board.independent_checked_directory::<false>(mv,&mut directory)
                    .map_err(|_| Input(CertificationError::InvalidMove { ply }))?;
            }
        }
        poll().map_err(Consumer)?;
        Ok(CheckedObservation {
            terminal: board,
            observed_plies,
            validated_plies: bytes.len() / 2,
        })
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
