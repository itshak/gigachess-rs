# Round 40: exact pre-mutation checker geometry

Round 34 champion is the reference. The original native trusted replay is materially slower than Shakmaty, which receives expanded moves and does not maintain our same cached Polyglot/checker contract. Do not remove caches or change the wire input.

For an ordinary move the post-move occupancy is (old_occupied & !source) | destination. All old attacking pieces except the mover remain in place, including on captures (the captured piece belongs to the opponent). Compute old near/slider candidates excluding the source, insert the destination into the moving role, and evaluate slider blockers using the new occupancy. This is exact even when the opponent was already in check; no legal-position shortcut is required. Castling, promotion, en passant and null moves retain their existing paths.

The aim is to schedule independent attack geometry before mutation/hash stores and allow constant specialization of pawn and knight masks. Round 14's older prediction experiment used between-mask iteration; these variants use the round 34 arithmetic checker approach or normal slider lookups.

Models: role-precheck-hq (specialized role kernels only), all-precheck-hq (also generic ordinary kernel), all-precheck-magic (regular slider lookups instead of HQ). All use the round 34 champion feature list; no round 38/39 candidates silently enabled. Each gets all six platform/mode configurations, ABBA, release correctness gates, 87 original strict rows and supplemental snapshot batches.

The HQ full variant passed all 58 local library tests including a new differential checker test visiting >50,000 legal ordinary moves from deterministic random games. The regular-slider variant passed the same targeted test. Performance and complete cross-platform regression gates remain pending.
