from pathlib import Path
board = Path("src/board.rs")
s = board.read_text()
anchor = "    /// Empty board with White to move."
assert s.count(anchor) == 1
board.write_text(s.replace(anchor,"    #[inline]\n    pub(crate) fn exchange_planes(&self) -> ([u64; 6], [u64; 2]) {\n        (self.roles, self.occ)\n    }\n\n"+anchor))
p = Path("src/see.rs")
s = p.read_text()
begin = s.index("        let mut result = Self {", s.index("fn from_board"))
end = s.index("\n    }", begin)
p.write_text(s[:begin] + "        let (roles, colors) = board.exchange_planes();\n        Self { roles, colors }" + s[end:])
