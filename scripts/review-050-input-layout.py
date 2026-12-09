"""Independent source layout arms retaining every corrected admission check."""
from pathlib import Path
import sys
p=Path("src/board.rs");s=p.read_text()
arm=sys.argv[1]
if arm=="admission":
    a="""                        if to != self.ep || to / 8 != if white { 5 } else { 2 } {
                            return false;
                        }
                        let victim = if white { to - 8 } else { to + 8 };
                        self.piece_bb(them, Role::Pawn) & bit(victim) != 0"""
    assert s.count(a)==1
    s=s.replace(a,"to == self.ep && self.valid_ep_victim(to, us)",1)
    a="    #[inline(always)]\n    fn is_pseudo_legal_with_code("
    assert s.count(a)==1
    s=s.replace(a,"""    // Rare diagonal-to-empty pawn capture; retain all metadata checks.
    #[inline(never)]
    fn valid_ep_victim(&self, to: u8, us: Color) -> bool {
        let white = us == Color::White;
        if to != self.ep || to / 8 != if white { 5 } else { 2 } {
            return false;
        }
        let victim = if white { to - 8 } else { to + 8 };
        self.piece_bb(us.other(), Role::Pawn) & bit(victim) != 0
    }

"""+a,1)
    a="    fn castle_path(&self, right_bit: usize)"
    assert s.count(a)==1
    s=s.replace(a,"    #[inline(never)]\n"+a,1)
elif arm=="transition":
    # Outline the complete public trusted transition instead of inlining
    # its many role/capture/null variants into each replay loop. All callers
    # retain the same legal-input and coherent cache preconditions.
    a="    #[inline(always)]\n    pub fn make_move_unchecked(&mut self, mv: Move) -> Undo"
    assert s.count(a)==1
    s=s.replace(a,"    #[inline(never)]\n    pub fn make_move_unchecked(&mut self, mv: Move) -> Undo",1)
else:
    raise ValueError(arm)
p.write_text(s)
