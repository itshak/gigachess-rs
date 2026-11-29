# Round 41: measured combinations, not speculative feature stacking

Round 38 all 30 jobs passed: quiet 494/522 (487 >=3%), castle 493 (477), combined 488 (473), EP 487 (477), repeat 487 (473). Historical best 497/522 (485 >=3%). Round 39 all 24 passed: align16 488, fused aligned 485, fused hot 483, fused88 482. Reject compact layouts for now; neither snapshot nor overall win count improved. Round 40 partial (10/18): role precheck 392/435, all HQ 322/348, all regular sliders 83/87. Paired replay speed ratios 0.830, 0.849, 0.855 respectively. Do not adopt precheck pending full evidence.

Preserve complete strict-gate reports for rounds 38 and 39 and explicitly label incomplete round 40 reports. Each candidate is compared against its same-job baseline with unchanged native workloads. No historical record is reclassified.

Run four 6-platform variants, all starting from the round 34 champion and quiet specialization:
- quiet-repeat: independently reproduce round 38's strongest candidate;
- quiet-castle: isolate castle gating from the unsuccessful three-way EP combination;
- quiet-geometry: combine quiet specialization with round 35 geometry role decoding, which previously scored 494/522 without the role kernel;
- quiet-capture-key: combine quiet specialization with round 37 fused capture hashing, previously 493/522 without the role kernel.

Geometry and fused capture-key paths may primarily affect generic ordinary transitions; the pawn/knight role kernels can bypass them. Do not infer additive gains. Retain all correctness gates, strict 522 cases and paired ABBA benchmark method. No release until measured and repeated.
