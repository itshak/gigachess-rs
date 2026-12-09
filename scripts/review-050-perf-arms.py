#!/usr/bin/env python3
"""Isolated safe optimizations. Apply only inside disposable hosted CI trees."""
import sys
from pathlib import Path
arm=sys.argv[1]
if arm=="planes":
    board=Path("src/board.rs")
    s=board.read_text()
    anchor="    /// Empty board with White to move."
    assert s.count(anchor)==1
    board.write_text(s.replace(anchor,"    #[inline]\n    pub(crate) fn exchange_planes(&self) -> ([u64; 6], [u64; 2]) {\n        (self.roles, self.occ)\n    }\n\n"+anchor))
    p=Path("src/see.rs");s=p.read_text()
    a=s.index("        let mut result = Self {",s.index("fn from_board"))
    b=s.index("\n    }",a)
    p.write_text(s[:a]+"        let (roles, colors) = board.exchange_planes();\n        Self { roles, colors }"+s[b:])
elif arm=="events":
    p=Path("src/move_event.rs");s=p.read_text()
    a="    match board.piece_at(to) {"
    assert s.count(a)==1
    s=s.replace(a,"""    captured_with_destination(board, from, to, mover, board.piece_at(to))
}

#[inline]
fn captured_with_destination(
    board: &Board,
    from: Square,
    to: Square,
    mover: Piece,
    destination: Option<Piece>,
) -> Option<CapturedPiece> {
    match destination {""",1)
    s=s.replace("let captured = captured_piece(board, from, encoded_to, mover);",
                "let captured = captured_with_destination(board, from, encoded_to, mover, destination);",1)
    s=s.replace("        let mover = board.piece_at(from)?;", "        let mover = Piece::from_code(board.piece_code_at_color(from.0, side))?;",1)
    # Invariant: Move::from masks to a valid square; fixed destination file.
    s=s.replace("Square::from_coords(if kingside { 6 } else { 2 }, from.rank())",
                "Square((from.0 & 56) | if kingside { 6 } else { 2 })")
    s=s.replace("Square::from_coords(if kingside { 5 } else { 3 }, from.rank())",
                "Square((from.0 & 56) | if kingside { 5 } else { 3 })")
    p.write_text(s)
elif arm=="list":
    p=Path("src/movegen.rs");s=p.read_text()
    a=s.index("impl MoveSink for MoveList {")
    b=s.index("// Two moves per loop",a)
    s=s[:a]+"""impl MoveSink for MoveList {
    #[inline(always)]
    fn push_targets(&mut self, from: u8, mut targets: u64) {
        let end = self.len + targets.count_ones() as usize;
        for slot in &mut self.buf[self.len..end] {
            let to = pop_lsb(&mut targets);
            slot.write(Move(from as u16 | ((to as u16) << 6)));
        }
        self.len = end;
    }

    #[inline(always)]
    fn push_pawn_targets_offset(&mut self, mut targets: u64, offset: i8) {
        let end = self.len + targets.count_ones() as usize;
        for slot in &mut self.buf[self.len..end] {
            let to = pop_lsb(&mut targets);
            slot.write(Move((to as i16 - offset as i16) as u16 | ((to as u16) << 6)));
        }
        self.len = end;
    }

    #[inline(always)]
    fn push_pawn_promotions_offset(&mut self, mut targets: u64, offset: i8) {
        let end = self.len + 4 * targets.count_ones() as usize;
        for slots in self.buf[self.len..end].chunks_exact_mut(4) {
            let to = pop_lsb(&mut targets);
            let base = (to as i16 - offset as i16) as u16 | ((to as u16) << 6);
            for (i,slot) in slots.iter_mut().enumerate() {
                slot.write(Move(base | (((i+1) as u16) << 12)));
            }
        }
        self.len = end;
    }

    #[inline(always)]
    fn push_one(&mut self, mv: Move) {
        self.buf[self.len].write(mv);
        self.len += 1;
    }
}

"""+s[b:]
    p.write_text(s)
    p=Path("src/board.rs");s=p.read_text()
    a="""        let mut out = ArrayVec::new();
        self.generate_moves_cached(&mut out);
        out"""
    assert a in s
    s=s.replace(a,"""        let mut out = crate::movegen::MoveList::new();
        self.generate_moves_cached(&mut out);
        out.into_arrayvec()""",1)
    p.write_text(s)
elif arm=="hash":
    p=Path("src/zobrist.rs");s=p.read_text()
    a="""    assert!(sq.index() < 64, "square out of range");
    POLYGLOT_RANDOM_ARRAY[PIECE_BASE + 64 * (2 * role.index() + color.index()) + sq.index()]"""
    assert a in s
    s=s.replace(a,"""    let (rows, _) = POLYGLOT_RANDOM_ARRAY[..CASTLE_BASE].as_chunks::<64>();
    rows[2 * role.index() + color.index()][sq.index()]""",1)
    # Constant unused only in this experiment; no new unsafe indexing.
    s=s.replace("const PIECE_BASE: usize = 0;\n","")
    p.write_text(s)
else:
    raise ValueError(arm)
