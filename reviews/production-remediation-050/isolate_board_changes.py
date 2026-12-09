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
else:
    raise ValueError(arm)
p.write_text(s)
