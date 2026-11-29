// 16-bit packed `Move` (moves2 wire format):
//   word = from | (to << 6) | (promo << 12)
// where promo: 0 = none, 1 = knight, 2 = bishop, 3 = rook, 4 = queen.
//
// SPDX-License-Identifier: MIT

use crate::types::{Role, Square};

/// A chess move packed into 16 bits (the `moves2` binary database format).
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature="exp-promotion-word-store",repr(transparent))]
pub struct Move(pub u16);

impl Move {
    /// The null move: a pass, changing nothing but the side to move.
    ///
    /// ChessBase (.cbh) databases encode a pass as the single word `0xffff` in the
    /// `moves2` stream, so this is the word a decoder produces and the word a
    /// re-encoder must accept. No legal move can collide with it: the low 12 bits
    /// are the from/to squares and the top 4 the promotion role, and `0xffff`
    /// would decode as a knight promoting onto square 63, which no move generation
    /// path can produce. One `u16` compare is the whole test.
    ///
    /// A pass is **not** in [`Board::legal_moves`], is illegal while the side to
    /// move is in check, and pairs with [`Board::unmake_null_move`] — never with
    /// [`Board::unmake_move`], which asserts on a null word.
    pub const NULL: Move = Move(0xffff);

    /// True for [`Move::NULL`], the pass.
    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == 0xffff
    }

    /// Packs `from`, `to` and an optional promotion role into 16 bits.
    #[inline]
    pub const fn new(from: Square, to: Square, promo: Option<Role>) -> Move {
        let p = match promo {
            None => 0u16,
            Some(r) => r as u16,
        };
        Move((from.0 as u16) | ((to.0 as u16) << 6) | (p << 12))
    }

    /// Quiet (non-capturing, non-promoting) move.
    #[inline(always)]
    pub const fn quiet(from: Square, to: Square) -> Move {
        Move((from.0 as u16) | ((to.0 as u16) << 6))
    }

    /// Capture move without promotion.
    #[inline(always)]
    pub const fn capture(from: Square, to: Square) -> Move {
        Move((from.0 as u16) | ((to.0 as u16) << 6))
    }

    /// Origin square.
    #[inline]
    pub const fn from(self) -> Square {
        Square((self.0 & 0x3f) as u8)
    }

    /// Destination square.
    #[inline]
    pub const fn to(self) -> Square {
        Square(((self.0 >> 6) & 0x3f) as u8)
    }

    /// Promotion role, if any.
    #[inline]
    pub const fn promotion(self) -> Option<Role> {
        Role::from_promo_bits(self.0 >> 12)
    }

    /// Direct standard ASCII UCI rendering, with canonical king-to-rook castling.
    #[cfg(feature="exp-uci-direct")]
    #[inline]
    pub fn to_uci_string(self)->String {
        if self.is_null(){return String::from("0000");}
        let [ff,fr]=self.from().to_alg();let [tf,tr]=self.to().to_alg();
        #[cfg(feature="exp-uci-bytes")]
        {
            let mut bytes=[ff,fr,tf,tr,0];
            let n=if let Some(p)=self.promotion(){bytes[4]=p.char_upper().to_ascii_lowercase() as u8;5}else{4};
            // SAFETY: square coordinates and promotion letters are ASCII.
            return unsafe{String::from_utf8_unchecked(bytes[..n].to_vec())};
        }
        #[allow(unreachable_code)]
        let mut s=String::with_capacity(if self.promotion().is_some(){5}else{4});
        s.push(ff as char);s.push(fr as char);s.push(tf as char);s.push(tr as char);
        if let Some(p)=self.promotion(){s.push(p.char_upper().to_ascii_lowercase());}
        s
    }

    /// Raw 16-bit word for the `moves2` wire format.
    #[inline]
    pub const fn word(self) -> u16 {
        self.0
    }

    /// Reconstructs a move from its raw 16-bit `moves2` word.
    #[inline]
    pub const fn from_word(w: u16) -> Move {
        Move(w)
    }
}

impl core::fmt::Display for Move {
    /// Renders the move in UCI notation (e.g. `e2e4`, `e7e8q`).
    ///
    /// [`Move::NULL`] renders as `0000`, the UCI spelling of a pass.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.is_null() {
            return f.write_str("0000");
        }
        let [ff, fr] = self.from().to_alg();
        let [tf, tr] = self.to().to_alg();
        #[cfg(feature = "exp-uci")]
        {
            let mut bytes = [ff, fr, tf, tr, 0];
            let len = if let Some(p) = self.promotion() { bytes[4] = p.char_upper().to_ascii_lowercase() as u8; 5 } else { 4 };
            return f.write_str(core::str::from_utf8(&bytes[..len]).expect("UCI is ASCII"));
        }
        #[allow(unreachable_code)]
        write!(f, "{}{}{}{}", ff as char, fr as char, tf as char, tr as char)?;
        if let Some(p) = self.promotion() {
            write!(f, "{}", p.char_upper().to_ascii_lowercase())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Color, Piece};

    #[test]
    fn round_trip_packing() {
        for from in 0..64u8 {
            for to in 0..64u8 {
                let promos: [Option<Role>; 6] = [
                    None,
                    Some(Role::Knight),
                    Some(Role::Bishop),
                    Some(Role::Rook),
                    Some(Role::Queen),
                    Some(Role::King), // king "promo" bit = 5: encodes losslessly too
                ];
                for promo in promos {
                    let mv = Move::new(Square(from), Square(to), promo);
                    assert_eq!(mv.from(), Square(from));
                    assert_eq!(mv.to(), Square(to));
                    assert_eq!(mv.promotion(), promo.filter(|r| *r != Role::King));
                    assert_eq!(Move::from_word(mv.word()), mv);
                    // Bit layout exactly per spec.
                    assert_eq!(mv.0 & 0x3f, from as u16);
                    assert_eq!((mv.0 >> 6) & 0x3f, to as u16);
                    assert_eq!(mv.0 >> 12, promo.map(|r| r as u16).unwrap_or(0));
                }
            }
        }
    }

    #[test]
    fn display_uci() {
        assert_eq!(
            Move::new(Square::from_alg("e2").unwrap(), Square::from_alg("e4").unwrap(), None)
                .to_string(),
            "e2e4"
        );
        assert_eq!(
            Move::new(
                Square::from_alg("e7").unwrap(),
                Square::from_alg("e8").unwrap(),
                Some(Role::Queen)
            )
            .to_string(),
            "e7e8q"
        );
    }

    #[test]
    fn quiet_and_capture_constructors() {
        let from = Square::from_alg("e2").unwrap();
        let to = Square::from_alg("e4").unwrap();
        let q = Move::quiet(from, to);
        assert_eq!(q, Move::new(from, to, None));
        assert_eq!(q.from(), from);
        assert_eq!(q.to(), to);
        assert_eq!(q.promotion(), None);

        let c = Move::capture(from, to);
        assert_eq!(c, Move::new(from, to, None));
        assert_eq!(c.from(), from);
        assert_eq!(c.to(), to);
        assert_eq!(c.promotion(), None);
    }

    #[test]
    fn piece_code_layout_matches_color_index() {
        // Mailbox code = color_index * 6 + role (White = 1, Black = 0).
        let wq = Piece::new(Color::White, Role::Queen);
        assert_eq!(wq.code(), 10);
        let bq = Piece::new(Color::Black, Role::Queen);
        assert_eq!(bq.code(), 4);
    }
}
