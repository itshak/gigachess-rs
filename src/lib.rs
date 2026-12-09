//! Chess and Chess960 rules, compact replay, and portable Board96 positions.
//!
//! ```
//! use gigachess::{Board, Move, Square};
//!
//! let mut board = Board::startpos();
//! let mv = Move::quiet(Square::new(12), Square::new(28));
//! board.play(mv)?;
//! assert_eq!(board.zobrist(), 0x823c_9b50_fd11_4196);
//! let restored = Board::from_board96(&board.to_board96()?)?;
//! assert_eq!(restored.checkers_bb(), board.checkers_bb());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

// SPDX-License-Identifier: MIT

pub mod attacks;
pub mod bitboard;
pub mod board;
pub mod database;
pub mod fen;
pub mod geometry;
pub mod movegen;
pub mod moves;
pub mod move_event;
mod polyglot_keys;
pub mod reach;
pub mod replay;
pub mod san;
pub mod see;
pub mod types;
pub mod zobrist;

pub use board::{
    Board, Board96Error, Board96Fields, IllegalMove, Undo, BOARD96_SIZE, BOARD96_VERSION,
};

pub use moves::Move;
pub use reach::ReachSignature;
pub use replay::{replay_moves2_trusted, Flow};
pub use types::{Color, Piece, Role, Square, Variant};
