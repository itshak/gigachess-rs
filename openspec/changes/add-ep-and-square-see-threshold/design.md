## Decisions
Reuse the existing repetition-key legal EP calculation, at most two pawn
origins and the qualified is_legal primitive. Share initial square capture
enumeration between exact and threshold SEE. Preserve the distinction
between no admissible capture and a failed threshold. Check all promotion
choices and both modes, including special capture cases. No new storage
or chess database dependencies. Candidate release 0.4.1 only after
qualification and owner authorization.


## Architecture boundary and release

Review of ChessDB 93af12d679a58d30bb6d12ff4c005ce1d55371a7 confirms
canonical MoveEvent ownership. Check/double-check and terminal facts
come from existing maintained board state and count_legal_moves. No
additional representation or classifier is needed.

Rayon is used in exactly two runtime entry points, replay_moves2_batch
and database::position_stats. The former is a generic parallel convenience;
the latter imposes game-index and witness aggregation policy and belongs
above chess core. Recommend the next coordinated breaking minor (0.5.0):
move/remove position_stats and MoveStats in favor of ChessDB/backend
aggregation, retain scalar replay and movetext codecs (rename database to
codec if coordinated), gate batch replay with an explicit opt-in parallel
feature and optional Rayon; no aliases or compatibility facade. Do not
silently change feature/API availability in 0.4.1. P0 must inventory actual
consumers and coordinate this minor before it is implemented.

Release is manual and requires exact source qualification, version tag,
separate environment approval, verified crate artifact and OIDC Trusted
Publishing. Compare published bytes and registry index checksum against
the verified package. No tag-push publication.
