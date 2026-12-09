"""Two independent SEE execution optimizations; no change to public validation."""
from pathlib import Path
import sys
arm=sys.argv[1]
p=Path("src/see.rs")
s=p.read_text()
if arm=="ceiling":
    # Every recapture consumes the current victim and may add promotion
    # value. Optional stopping means the recursive reply is nonnegative.
    # Non-promotion target ranks therefore have a strict material ceiling.
    a="""    alpha = alpha.max(0);
    let origins = pos.attackers(target, side);"""
    assert s.count(a)==1
    s=s.replace(a,"""    alpha = alpha.max(0);
    let ordinary_target = target.rank() != 0 && target.rank() != 7;
    let victim_value = values.value(victim);
    if ordinary_target && alpha >= victim_value {
        return 0;
    }
    let origins = pos.attackers(target, side);""",1)
    a="""                if alpha >= beta {
                    return best;
                }"""
    assert s.count(a)==1
    s=s.replace(a,"""                if alpha >= beta || (ordinary_target && alpha >= victim_value) {
                    return best;
                }""",1)
elif arm=="source":
    # Resolve the source once, on the known side, then use the existing
    # validation implementation with that exact piece code.
    q=Path("src/board.rs")
    board=q.read_text()
    a="    fn is_pseudo_legal_with_code(&self, mv: Move, code: u8) -> bool {"
    assert board.count(a)==1
    q.write_text(board.replace(a,"    pub(crate) fn is_pseudo_legal_with_code(&self, mv: Move, code: u8) -> bool {",1))
    a="""    if mv.is_null() || !board.is_pseudo_legal(mv) {
        return None;
    }
    let side = board.turn();
    let from = mv.from();
    let to = mv.to();
    let piece = board.piece_at(from)?;"""
    assert s.count(a)==1
    s=s.replace(a,"""    if mv.is_null() {
        return None;
    }
    let side = board.turn();
    let from = mv.from();
    let to = mv.to();
    let code = board.piece_code_at_color(from.0, side);
    let piece = Piece::from_code(code)?;
    if !board.is_pseudo_legal_with_code(mv, code) {
        return None;
    }""",1)
else:
    raise ValueError(arm)
p.write_text(s)
