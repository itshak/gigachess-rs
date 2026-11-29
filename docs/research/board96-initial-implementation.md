# Board96 v1 initial implementation

Candidate branch feat/shared-native-board-96; version 0.3.0, unpublished.
Native Board size/offset compile-time assertions; actual layout unchanged.
Checked explicit LE codec, zero padding and inactive rook metadata, validated
piece masks, kings, EP, rights, clocks, checkers and Polyglot, plus direct
Board96Fields import with recomputed caches. No unsafe raw memory exposure.
Clock overflow now saturates at u16::MAX; previous fullmove uses spare Undo
padding so exact reversal works even at saturation. FEN X-FEN parsing
correctly selects nonstandard rook when the conventional square lacks one;
rendering names a nonouter original rook explicitly. Tests pass locally.
Shared fixtures: 19 rows, SHA256
28f22d9e08aed6a758ae8e57a18a2f2598100464d158bab342fa3faf375e7b36.
JS independently matches every before/after byte. Local oracle comparison
checks 5362 roots, all generated moves and null when legal, exact resulting
bytes. Further CI, benchmark selection, app migration and publication pending.
