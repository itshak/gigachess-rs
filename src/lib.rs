// TurboChess-RS: ultra-high-performance, 100% MIT-licensed chess engine,
// PEXT/Fancy Magic move generator, 16-bit moves2 replay engine.
//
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
