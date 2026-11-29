// SPDX-License-Identifier: MIT
//! Line-based cross-language test oracle, not part of the library API.
//! Input: Board96 hex. Output: sorted legal packed word and resulting
//! canonical Board96 hex, including null when legal, for each move.
use gigachess::{Board, Move};
use std::io::{self, BufRead, Write};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line?;
        if line.len() != 192 {
            return Err("bad fixture length".into());
        }
        let bytes = (0..96)
            .map(|i| u8::from_str_radix(&line[2 * i..2 * i + 2], 16))
            .collect::<Result<Vec<_>, _>>()?;
        let b = Board::from_board96(&bytes)?;
        let mut moves = b
            .legal_moves()
            .into_iter()
            .map(|m| m.word())
            .collect::<Vec<_>>();
        if b.is_legal(Move::from_word(0xffff)) {
            moves.push(0xffff);
        }
        moves.sort_unstable();
        for word in moves {
            let mut child = b;
            child.play(Move::from_word(word))?;
            write!(out, "{word:04x}:{};", hex(&child.to_board96()?))?;
        }
        writeln!(out)?;
    }
    Ok(())
}
