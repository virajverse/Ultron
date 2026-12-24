# 03 — Memory, Knowledge, Learning, and Metacognition Spec

> **Grounded 100% in:** `00_THE_PHYSICS_OF_INTELLIGENCE_CANON.md` (Chapters 8, 10, 11 & Laws 2, 7, 10, 11, 13, 15, 16, 18, 19)  
> **7-Question Gate Status:** PASSED (Zero biological sleep metaphors, zero model/DB lock-in, universal causal invariants)

---

## 1. Strict Epistemic Architecture: Memory vs Knowledge vs World
- **Episodic Memory:** Chronological, causally linked record of *experienced events* (`what happened, what was predicted, what was done, what resulted`).
- **Knowledge (`Laws 7, 19`):** Compressed, validated understanding of *invariant relationships, patterns, causes, and preconditions* operating **inside the World**.
- **World (`Ch. 7`):** Present coherent integration combining current Reality estimates + active Knowledge + calibrated uncertainties.

---

## 2. Episodic Memory Specification
1. **Universal Causal Episode Envelope:** Every recorded experience preserves:
   - `episode_id` and monotonic causal timestamp,
   - active context references (World stratum snapshot, active Goals, Self-Body capability state),
   - **Pre-Action Prediction** (expected state transition & stated confidence),
   - **Committed Decision & Rationale** (plus rejected candidate alternatives),
   - **Observed Outcome & Verification Status** (`VERIFIED_MATCH | MISMATCH | PARTIAL | UNKNOWN`),
   - **Prediction Error Magnitude & Attribution**,
   - **Source Provenance & Epistemic Tag**.
2. **Unbiased Retrieval:** Memory retrieval surfaces **both** confirming successes and contradicting failures/counterexamples relevant to present context; failure evidence must never be hidden.
3. **Preservative Compression:** Distant routine episodes may be abstracted into higher-order summaries and generalized principles to preserve clarity, **provided failure provenance, root causes, and unresolved contradictions are never silently erased**.

---

## 3. Knowledge Representation & Generalization (`Laws 7, 19`)
1. **Structure of a Knowledge Unit:** Validated Knowledge captures *why and when* something holds rather than memorizing isolated instances:
   - **Causal / Structural Principle:** Relation (`Preconditions + Action/Cause -> Mechanism -> Expected Effect`),
   - **Validity Boundaries:** Exact preconditions and contexts where the principle holds vs breaks,
   - **Confidence & Evidence Weight:** Grounded frequency of successful empirical prediction vs contradictions,
   - **Counterexamples:** Recorded cases where expected outcomes deviated (`Law 15`).
2. **Generalization Invariant (`Law 19`):** True intelligence abstracts **transferable principles** valid across unseen environments rather than overfitting to specific surface coordinates, exact phrasing, or one-off cases.

---

## 4. Prediction-Error Learning Lifecycle (`Laws 10, 11, 15, 16`)
Learning is an active, evidence-gated transformation of the internal World—never passive data accumulation or repetition alone.

### 4.1 Direct Experience Learning Loop
1. **Predict (`Law 8`):** Before observation or action, state expected outcome + preconditions + confidence inside the World.
2. **Observe Reality (`Law 1`):** Receive post-event observation provenance across boundary.
3. **Compute Prediction Error (`Law 15`):** Measure mismatch (`Observed - Predicted`). If `Observed == UNKNOWN`, suspend learning promotion and trigger observation inquiry rather than guessing.
4. **Diagnose Root Cause:** Attribute mismatch across: *false World state premise*, *missing precondition*, *wrong causal mechanism*, *noisy boundary sensor*, or *novel environmental rule*.
5. **Propose & Test Revision:** Generate hypothesis modifying preconditions, causal weights, or principle boundaries inside the World (`Law 10`).
6. **Verify Behavioral Improvement (`Ch. 8 & 11`):** Confirm that the revised World produces tighter future predictions or better outcomes under novel conditions (`Law 19`).

### 4.2 External Inquiry & Teacher Learning Loop
Information from an external teacher, manual, or external reference tool obeys strict epistemic discipline:
1. External claim enters strictly as **`HYPOTHESIS`** (`Information`, **never** immediate `VERIFIED` Knowledge).
2. Mind links claim to existing World concepts and asks: *Does this fit causal principles? What consequences does it predict?*
3. When possible, validate via low-risk empirical observation, prediction check, or logical consistency verification.
4. Only after verified integration and reusable application does it promote to trusted Knowledge.

### 4.3 Anti-Regression & Constitutional Boundary Lock
- **Evidence Protection:** A single unverified observation or low-confidence external claim **MUST NOT** silently overwrite high-evidence verified Knowledge.
- **Contradiction Investigation:** Conflicting evidence places affected Knowledge into **`CONTRADICTED`** state for targeted investigation; once verified revision succeeds, prior Knowledge transitions to **`SUPERSEDED`** with full causal counterexample provenance rather than blind erasure.
- **Invariant Constitutional Lock:** Empirical Learning may revise world models, causal principles, preferences, and operational policies, **but SHALL NEVER weaken, bypass, or overwrite Tier-1 Constitutional Constraints** (safety bounds, non-fabrication, and `UNKNOWN` epistemic honesty).

### 4.4 Continuous Internal Consolidation (Substrate-Free)
Triggered dynamically by accumulated prediction error, unresolved contradictions, and episodic backlog (never tied to biological circadian schedules):
- Abstract repeated verified episodes into compact general principles (`Law 19`).
- Re-score prediction calibration across recent outcomes.
- Run isolated counterfactual replay over failure/near-miss episodes (without mutating live action actuators).
- Prune redundant noise while preserving causal truth and provenance.

---

## 5. Metacognition & Epistemic Calibration (`Laws 2, 18`)
1. **Explicit `UNKNOWN` Sovereignty:** Every subsystem must distinguish *"known false"*, *"low confidence"*, and *"`UNKNOWN` (never observed/verified)"*. Converting `UNKNOWN` to silent nominal certainty is a critical defect.
2. **Confidence Calibration Audit:** Track empirical calibration by measuring whether stated confidence frequencies align with actual verified outcomes across comparable situations over time:
   - **Overconfidence Detected:** Narrow confidence margins and elevate pre-action verification thresholds.
   - **Underconfidence Detected:** Relax excessive hesitation once empirical success confirms reliability.
3. **Self-Limitation Awareness:** Before accepting or executing high-stakes goals, evaluate whether required World information, causal Knowledge, and attached Body capabilities actually exist—choosing **inquiry, decomposition, probing, or honest refusal** over blind guessing.
