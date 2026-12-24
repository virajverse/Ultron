# Real Learning System — Phase 10 Learning Engine

**Subsystem:** Learning System (Phase 10)
**Version:** 2.0.0 (Real Learning)
**Files:** `systems/learning/learning_engines/`

---

## 🧠 Human Analogy — Insaan Kaise Seekhta Hai?

Ek insaan teen tarike se seekhta hai:

| Type | Insaan | Brain System |
|------|--------|-------------|
| **Policy** | Baar baar same galti karna → technique change | `PolicyLearningEngine` |
| **Skill** | "Ye kaam har baar fail ho raha hai" → naya approach | `SkillLearningEngine` |
| **Knowledge** | "Ye concept maine 3 baar dekha" → confirm belief | `KnowledgeLearningEngine` |

---

## Pehle Kya Problem Thi?

```
Cycle 1:  SkillLearningEngine → "SKL-RETRY" proposal generated ← GENERIC
Cycle 2:  SkillLearningEngine → "SKL-RETRY" proposal generated ← SAME GENERIC
Cycle 3:  SkillLearningEngine → "SKL-RETRY" proposal generated ← STILL SAME

RESULT: Proposals generated, NOTHING actually learned. No LTM update.
        Brain propose karta tha, implement nahi karta tha.
```

**Root Causes:**
1. `PolicyLearningEngine` — hardcoded `error * 0.05`, no history, no trend analysis
2. `SkillLearningEngine` — always same `SKL-RETRY` regardless of actual failure type
3. `KnowledgeLearningEngine` — only looked at `unmapped_sensory_nodes`, no other sources
4. `_consolidate_candidates()` — **completely missing** → proposals never promoted to VERIFIED

---

## Ab Kya Hai?

### PolicyLearningEngine — Weighted Moving Average Error Tracking

```
Cycle 1:  error=0.30 → record → avg=0.30 → evidence=1 → NOT ENOUGH, wait
Cycle 2:  error=0.40 → record → WMA=0.34 → evidence=2 → NOT ENOUGH, wait
Cycle 3:  error=0.35 → record → WMA=0.35 → evidence=3 → ACT!
          → adaptive_lr = 0.03 * (1 + 0.35) = 0.0405
          → value.opportunity_weight delta = +/- 0.0405 * 0.35 = ±0.014
          → actual weight update generated ✅

Cycle 12: error=0.25 → avg=0.30 → trend=-0.08 (improving) → lr halved
          Brain recognizes "already getting better, be gentle" ✅
```

**Key improvements:**
- `_PolicyErrorTracker`: 20-cycle rolling window, exponential-weighted average
- Adaptive learning rate: `min(0.15, 0.03 × (1 + avg_error))`
- Trend detection: improving trend → reduce correction aggressiveness
- Evidence threshold: minimum 3 observations before any action

### SkillLearningEngine — Action-Specific Pattern Tracking

```
Before: task fails → "SKL-RETRY" (always)

After:
  navigate fails 3× → "SKL-FAIL-navigate-{cycle}" with:
    - failure_streak=3, failure_rate=1.00
    - failure_context: {error_code: "OBSTACLE", subsystem: "motion"}
    - recommendation: "refine_execution_parameters"
    - suggested_backoff: 1.5s
    - Also: decision.action_confidence_navigate -= 0.06

  navigate succeeds 5× (85%+) → "SKL-REINFORCE-navigate" with:
    - success_rate=0.90, new_confidence=0.962
    - recommendation: "promote_skill_confidence"
```

### KnowledgeLearningEngine — Multi-source Concept Accumulation

```
Cycle 1: perception sees "dog" → register (count=1, tentative)
Cycle 2: world_model adds "dog" → register (count=2)
          → count >= MIN_ENCOUNTERS (2) → Proposal generated:
            KNW-CONCEPT-dog: ConceptNode, confidence=0.70, attributes={...}
Cycle 3: "dog" seen again → proposal reinforced (count=3)
          → _consolidate_candidates() → PROMOTED TO VERIFIED IN LTM ✅
```

---

## The Missing Piece: `_consolidate_candidates()` — CANDIDATE → VERIFIED

This is the actual learning loop that was missing:

```python
# Every learn() cycle:
proposals = [...all generated proposals...]
for proposal in proposals:
    evidence_counter[proposal.proposal_id] += 1
    if evidence_counter[proposal.proposal_id] == 3:  # THRESHOLD MET
        # Build ConceptNode with TruthStatusEnum.VERIFIED
        # Store in LTM via ltm_system.store()
        # ← THIS IS ACTUAL LEARNING. Brain now KNOWS this as fact.
```

**Human Analogy:** Pehle brain sirf "shayad" kehta tha. Ab "haan, confirmed" kehta hai
jab 3+ baar wahi evidence mile. Exactly jaise insaan ka confirmation bias works in positive:
- Ek baar sun liya → note kiya
- Doosri baar confirm hua → zyaada confident
- Teesri baar → brain permanently store karta hai

---

## Evidence Flow

```
Learning Cycle Input
    ↓
PolicyLearningEngine  → WMA error analysis → LearningDelta (value weights)
SkillLearningEngine   → Streak detection  → LearningProposal (action-specific)
KnowledgeLearningEngine → Concept tracking → LearningProposal (ConceptNode)
    ↓
proposal_generator.consolidate()
    ↓
_apply_result()  → LTM / Value / Self sinks
    ↓
_consolidate_candidates()  ← NEW ✅
    ↓
proposal_id seen 3+ times → ConceptNode(VERIFIED) → ltm.store()
    ↓
ACTUAL PERSISTENT KNOWLEDGE IN LONG-TERM MEMORY ✅
```

---

## Files Changed

| File | Change |
|------|--------|
| `learning_engines/policy_learning.py` | Complete rewrite — WMA error tracking, adaptive LR |
| `learning_engines/skill_learning.py` | Complete rewrite — action-specific failure analysis |
| `learning_engines/knowledge_learning.py` | Complete rewrite — multi-source concept accumulation |
| `learning/system.py` | Added `_consolidate_candidates()` — CANDIDATE→VERIFIED pipeline |

> **Interface unchanged.** `ILearningStrategy.execute_learning()` signature same.
> **Backward compatible.** `process_feedback()` wrapper unchanged.

---

*Document Created: 26 July 2026 | Universe #1 Brain — Real Learning System*
