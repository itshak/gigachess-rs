"""Reconstruct independent board-kernel controls from exact accepted source trees."""
from pathlib import Path
import subprocess,sys
p=Path("src/board.rs")
s=p.read_text()
arm=sys.argv[1]
old=subprocess.check_output(["git","show","a4e5b5e7e33a4f63ed13910e25bde5fdeb7592b8:src/board.rs"],text=True)
if arm=="hq":
    # Retain reviewer cleanup and leaper calculation, but avoid the extra
    # singleton branch. Original HQ semantics are already qualified.
    a=s.index("        // One aligned enemy slider")
    b=s.index("        let mut result = leapers;",a)
    s=s[:a]+s[b:]
elif arm=="dispatch":
    # Restore only the original private dispatch and public wrapper.
    # Keep the new attack, SEE and database implementation intact.
    a=s.index("    /// Emit all legal moves into a caller-owned sink.")
    b=s.index("    /// Colour-templated generation core:",a)
    oa=old.index("    /// Generic move generation into any "+chr(96)+"MoveSink")
    ob=old.index("    /// Colour-templated generation core:",oa)
    s=s[:a]+old[oa:ob]+s[b:]
    assert s.count("self.generate_moves_into(&mut out);")==1
    s=s.replace("self.generate_moves_into(&mut out);","self.generate_moves_cached(&mut out);",1)
elif arm=="dispatch-min":
    # Keep the cleaned-up single dispatch; let LLVM decide whether to inline
    # the generic public wrapper, as on the previous qualified source.
    a="    #[inline(always)]\n    pub fn generate_moves_into<S: MoveSink>"
    assert s.count(a)==1
    s=s.replace(a,"    pub fn generate_moves_into<S: MoveSink>",1)
elif arm=="leaf-count":
    # Limit outlining to the private depth-two perft leaf counter. Do not
    # change the public bulk counter or public replay/movegen entry points.
    a="    pub fn perft(&self, depth: u32) -> u64 {"
    assert s.count(a)==1
    s=s.replace(a,"""    #[inline(never)]
    fn perft_leaf_count(&self) -> u64 {
        self.count_legal_moves() as u64
    }

"""+a,1)
    a="self.nodes += self.child.count_legal_moves() as u64;"
    assert s.count(a)==1
    s=s.replace(a,"self.nodes += self.child.perft_leaf_count();",1)
elif arm in ("copy-child","grouped-child"):
    # Perft only counts children. Never expose slim child state to callers.
    # A separate disposable child avoids making and unmaking the parent
    # and lets the compiler eliminate the unused Undo.
    a="                child: *self,\n                nodes: 0,"
    assert s.count(a)==1
    s=s.replace(a,"                parent: self,\n                nodes: 0,",1)
    a="struct PerftLeafSink {\n    child: Board,"
    assert s.count(a)==1
    s=s.replace(a,"struct PerftLeafSink<'a> {\n    parent: &'a Board,",1)
    s=s.replace("impl MoveSink for PerftLeafSink {","impl MoveSink for PerftLeafSink<'_> {",1)
    a="""        let undo = self.child.make_perft_internal(mv);
        self.nodes += self.child.count_legal_moves() as u64;
        self.child.unmake_move_perft(mv, undo);"""
    assert s.count(a)==1
    s=s.replace(a,"""        let mut child = *self.parent;
        child.make_perft_internal(mv);
        self.nodes += child.count_legal_moves() as u64;""",1)
    if arm=="grouped-child":
        a=s.index("    #[inline(always)]\n    fn push_targets(",s.index("impl MoveSink for PerftLeafSink"))
        b=s.index("    #[inline(always)]\n    fn push_pawn_promotions_offset(",a)
        # Reuse the existing ordinary child constructor, which already has
        # exact fallback for castling/EP. Only generator-proven ordinary
        # targets enter it; promotions retain the canonical perft path.
        s=s[:a]+"""    #[inline(always)]
    fn push_targets(&mut self, from: u8, mut targets: u64) {
        if targets == 0 { return; }
        let role = self.parent.role_at_occupied(from, self.parent.turn());
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let child = self.parent.ordinary_perft_child(from, to, role);
            self.nodes += child.count_legal_moves() as u64;
        }
    }
    #[inline(always)]
    fn push_pawn_targets_offset(&mut self, mut targets: u64, offset: i8) {
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let from = (to as i16 - offset as i16) as u8;
            let child = self.parent.ordinary_perft_child(from, to, 0);
            self.nodes += child.count_legal_moves() as u64;
        }
    }
"""+s[b:]
else:
    raise ValueError(arm)
p.write_text(s)
