"""Apply only to the fresh experiment checkout on a hosted runner."""
from pathlib import Path
p = Path("src/database.rs")
s = p.read_text()
start = s.index("    #[inline]", s.index("pub fn position_stats"))
end = s.index("\n}", start)
old = s[start:end]
new = old.replace("        start_fen: &str,", "        start: crate::Board,")
new = new.replace("if let Ok(mut board) = crate::fen::parse_fen(start_fen) {", "{\n            let mut board = start;")
new = new.replace('    #[cfg(feature = "parallel")]', '    let Ok(start) = crate::fen::parse_fen(start_fen) else { return HashMap::new(); };\n    #[cfg(feature = "parallel")]')
new = new.replace("observe(start_fen, local, item)", "observe(start, local, item)")
assert new != old and new.count("parse_fen(") == 1 and new.count("observe(start,") == 2
p.write_text(s[:start] + new + s[end:])
