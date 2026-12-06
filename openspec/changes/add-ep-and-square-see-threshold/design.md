## Decisions
Reuse the existing repetition-key legal EP calculation, at most two pawn
origins and the qualified is_legal primitive. Share initial square capture
enumeration between exact and threshold SEE. Preserve the distinction
between no admissible capture and a failed threshold. Check all promotion
choices and both modes, including special capture cases. No new storage
or chess database dependencies. Candidate release 0.4.1 only after
qualification and owner authorization.
