## Why

Whitespace-only slicing joins moves to annotation tokens and consumes the zero in a castling token as a move number.

## What Changes

Scan delimiters and line comments in the main line and nested variations. Recognize complete result and castle spellings before consuming numeric move-number prefixes. Reject truncation or document the accepted relaxed grammar. Retain borrowed byte ranges on the hot path.

## Capabilities

### Modified Capabilities

- `turbochess-rs-database-codecs` extends the existing requirements for this behavior.

## Impact

Movetext ingestion. The PGN layer owns tokenization while SAN owns move resolution.
