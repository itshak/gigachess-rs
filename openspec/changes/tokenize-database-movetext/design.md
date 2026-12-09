## Context

Whitespace-only slicing joins moves to annotation tokens and consumes the zero in a castling token as a move number.

## Goals / Non-Goals

Movetext ingestion. The PGN layer owns tokenization while SAN owns move resolution.

## Decisions

Scan delimiters and line comments in the main line and nested variations. Recognize complete result and castle spellings before consuming numeric move-number prefixes. Reject truncation or document the accepted relaxed grammar. Retain borrowed byte ranges on the hot path.

## Risks / Trade-offs

Exercise e4{book}, e4$1, nested RAV with semicolon comment containing a parenthesis, both castle sides and numeric results. Check exact error ply for malformed boundaries.

## Migration Plan

Qualify in isolation before integrating into the release branch. Preserve Board96 v1, the 16-bit canonical word and all valid Polyglot/FIDE vectors.
