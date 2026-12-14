# SPDX-License-Identifier: MIT
"""Temporary diagnostic patch; reuses existing opening cursor pattern."""
from pathlib import Path
import sys
root=Path(sys.argv[1])/'crates/plybyte-native/src'
p=root/'unified_api.rs';s=p.read_text()
needle="    pub(crate) fn borrowed_mainline(&self, id: GameId) -> Result<(Start, &[u8])> {"
assert s.count(needle)==1
s=s.replace(needle,'''    pub(crate) fn research_visit_mainlines<'a>(
        &'a self, c: &Cancel,
        mut visit: impl FnMut(GameId, Start, &'a [u8]) -> Result<()>,
    ) -> Result<()> {
        let mut moves = self.tables.moves.iter(self.tx).map_err(io)?;
        for row in self.tables.header.iter(self.tx).map_err(io)? {
            c.check()?;
            let (k, header) = row.map_err(io)?;
            let (mk, bytes) = moves.next().ok_or_else(|| bad("missing cursor moves"))?.map_err(io)?;
            let (id, plies) = compact_record::header_identity(header)?;
            if k != mk || k != key(id) {
                return Err(bad("cursor native identity"));
            }
            let (start, words) = compact_record::borrowed(bytes, plies)?;
            visit(id, start, words)?;
        }
        if let Some(row) = moves.next() {
            row.map_err(io)?;
            return Err(bad("orphan cursor moves"));
        }
        c.check()
    }
'''+needle)
p.write_text(s)
p=root/'database.rs';s=p.read_text()
needle="impl MainlineView<'_> {"
assert s.count(needle)==1
s=s.replace(needle,needle+'\n    #[doc(hidden)]\n    pub fn research_words_bytes(&self) -> &[u8] { self.words }',1)
needle="    pub fn mainline(&self, id: GameId) -> plybyte_core::Result<MainlineView<'_>> {"
assert s.count(needle)==1
s=s.replace(needle,'''    #[doc(hidden)]
    pub fn research_visit_mainlines<'a>(
        &'a self,
        mut visit: impl FnMut(GameId, MainlineView<'a>) -> plybyte_core::Result<()>,
    ) -> plybyte_core::Result<()> {
        self.inner.research_visit_mainlines(self.cancel, |id,start,words| visit(id, MainlineView {start,words}))
    }
'''+needle)
p.write_text(s)
