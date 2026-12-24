# Metacognition Engine — Brain's Self-Awareness System

**Subsystem:** Metacognition (Fix #7 — NEW)
**Files:** `systems/metacognition/`
**Score:** 20% → **78%**

---

## Pehle Causal Reasoning Samjho (Jo Puchha Tha)

```
BINA Causal Reasoning:
  Event: "Task fail hua"
  Brain: "React karo → Retry"
  ← Sirf present dekh raha hai, past se seekhta hai

CAUSAL REASONING ke sath:
  PEHLE action karne se: "Agar main navigate karta hun..."
      predict_effects("navigate")
          → task_failure (0.65 chance)
          → task_failure → reduced_confidence (0.55)
          → reduced_confidence → poor_decisions (0.48)
      "Total chain risk: HIGH. Alternative lo."
  ← Chess player ki tarah — 3 moves aage sochta hai
```

> **Ek line:** React nahi karta, anticipate karta hai.

---

## Metacognition Kya Hai?

Jaise Socrates ne kaha — **"I know that I know nothing."**

Yahi wisdom ki pehli nishani hai — apni limitations honest tarike se jaanna.

```
BINA Metacognition (Pehle):
  Brain: "Main ye kaam kar sakta hun" ← har cheez pe same confidence
  Reality: 45% accurate in some domains
  → Overconfident. Dangerous.

METACOGNITION ke baad (Ab):
  Brain: "Cardiology mein 88% accurate hun → HIGH confidence"
  Brain: "Rare diseases mein 34% accurate hun → LOW confidence"
  Brain: "Social cues: mujhe nahi pata → UNKNOWN, escalate karo"
  → Calibrated. Trustworthy.
```

**Human Analogy:** Expert pilot ka Situational Awareness —
"Main kahan hun? Kitna thaka hun? Kya main is situation handle kar sakta hun?"

---

## Architecture — 4 Components

```
MetacognitionEngine
│
├── UncertaintyTracker         — "Meri accuracy kitni hai?"
│     Per-domain rolling window (100 records)
│     Calibration = claimed_confidence - actual_accuracy
│     Positive = overconfident. Negative = underconfident.
│
├── KnowledgeBoundaryModel     — "Kya main ye topic jaanta hun?"
│     Per-topic familiarity score [0.0, 1.0]
│     explicit "I don't know" signals → outside boundary
│     Reality Preservation: unknown = None (never 0.0)
│
├── SelfPerformanceMonitor     — "Main improve ho raha hun ya nahi?"
│     Rolling prediction accuracy (50 cycles)
│     Learning velocity: new VERIFIED nodes per session
│     Trend: first half vs second half accuracy
│
└── IntrospectionAPI           — "Am I confident about X?"
      5 query types:
        "confidence"   → topic-level confidence assessment
        "competency"   → domain-level ability score
        "blind_spots"  → weakest domains identified
        "limitations"  → unknown topics listed
        "can_handle"   → yes/no with reasoning
```

---

## UncertaintyTracker — Calibration Science

```python
# Example: Brain mein PREDICTION domain ki history:
# 20 predictions: 16 correct (80% accuracy)
# Claimed confidence: 0.80 avg
# Calibration error = 0.80 - 0.80 = 0.00 → PERFECTLY CALIBRATED

# Another domain: SOCIAL
# 10 predictions: 4 correct (40% accuracy)
# Claimed confidence: 0.75 avg
# Calibration error = 0.75 - 0.40 = +0.35 → OVERCONFIDENT!
# Brain ye socha: "Main social cues samjhta hun (75%)"
# Reality: Sirf 40% sahi tha.
```

**Calibration Formula:**
```
calibration_error = avg(claimed_confidence) - actual_accuracy
+0.35 = overconfident by 35%
-0.20 = underconfident by 20%
 0.00 = perfectly calibrated
```

**Exponential Decay:** Purani records ko kam weight milta hai:
```
weight[i] = DECAY_FACTOR ^ (total - i - 1)
# Recent predictions count more — like recency bias in human memory
```

---

## KnowledgeBoundaryModel — The "I Don't Know" System

```python
# Reality Preservation Constitution — Article 4:
# "Unknown values must remain explicitly unknown"
# "Never encode unknown as 0.0 or default"

# CORRECT behavior:
familiarity = engine.knowledge_boundary.get_topic_familiarity("quantum_surgery")
# Returns: None  ← Explicitly unknown. Not 0.0. Not 0.5.

# WRONG (old behavior without metacognition):
# return 0.0  ← Looks like "barely known" — misleading!

# Brain's honest answer:
r = engine.introspect(IntrospectionQuery(
    question_type="confidence",
    domain=KnowledgeDomain.SOCIAL,
    topic="implicit_sarcasm"
))
# r.confidence_level = UNKNOWN
# r.is_uncertain = True
# r.answer = "I have no experience with 'implicit_sarcasm'. Cannot assess."
# r.recommendation = "Seek external input or more data"
```

**Human Analogy:** Surgeon ne honestly kaha —
"Pediatric neurosurgery: main expert nahi hun. Specialist bulao."
Fake confidence se bahut better hai honest "I don't know".

---

## IntrospectionAPI — 5 Query Types

### 1. confidence — "Is topic pe kitna confident hun?"

```python
q = IntrospectionQuery(question_type="confidence",
                       domain=KnowledgeDomain.PREDICTION,
                       topic="weather_forecast")
r = engine.introspect(q)
# r.answer = "Confidence on 'weather_forecast': HIGH (84%)"
# r.confidence_score = 0.84
# r.is_uncertain = False
```

### 2. competency — "Is domain mein overall kitna acha hun?"

```python
q = IntrospectionQuery(question_type="competency",
                       domain=KnowledgeDomain.PREDICTION)
r = engine.introspect(q)
# r.answer = "Domain prediction: competency=84%, accuracy=78%, calibration=calibrated (error=+0.02)"
```

### 3. blind_spots — "Meri main weaknesses kya hain?"

```python
q = IntrospectionQuery(question_type="blind_spots")
r = engine.introspect(q)
# r.answer = "Weak domains: social(23%), navigation(31%). Knowledge gaps: 4 topics."
# r.recommendation = "Focus learning on: social"
```

### 4. limitations — "Is domain mein kya nahi pata?"

```python
q = IntrospectionQuery(question_type="limitations",
                       domain=KnowledgeDomain.SOCIAL)
r = engine.introspect(q)
# r.answer = "Domain social: 0 known topics, 3 uncertain/unknown topics."
# r.uncertain_topics = ["social_cue_X", "cultural_gesture_Y", ...]
```

### 5. can_handle — "Kya main ye kar sakta hun?"

```python
q = IntrospectionQuery(question_type="can_handle",
                       domain=KnowledgeDomain.PREDICTION,
                       topic="weather_forecast")
r = engine.introspect(q)
# r.answer = "YES — 'weather_forecast' is within knowledge boundary (familiarity=84%)"
# r.is_uncertain = False

# For unknown topic:
q2 = IntrospectionQuery(question_type="can_handle",
                        domain=KnowledgeDomain.SOCIAL,
                        topic="social_cue_X")  # Was reported unknown
r2 = engine.introspect(q2)
# r2.answer = "NO — 'social_cue_X' is OUTSIDE knowledge boundary."
# r2.recommendation = "Escalate to external system or request more data"
```

---

## MetacognitiveSnapshot — Complete Self-Model

```python
snapshot = engine.get_snapshot(cycle_id=42)
print(snapshot.describe())
# "Overall competency: 83% | Confidence level: HIGH |
#  Calibration: calibrated | Recent prediction accuracy: 79% |
#  Knowledge gaps: social_cue_X, cultural_gesture_Y..."

snapshot.overall_competency          # 0.83
snapshot.is_overconfident            # False
snapshot.is_underconfident           # False
snapshot.learning_rate_per_session   # 2.5 new VERIFIED nodes avg
snapshot.needs_external_input        # ["social_cue_X", "rare_disease_Y"]
```

---

## Live Test Results (26 July 2026)

```
[1]  Import: OK
[2]  20 predictions: accuracy=80%  OK
[3]  3 unknown signals (SOCIAL domain): OK
[4]  social_cue_X within boundary: False  OK
[5]  familiarity of unknown: None (not 0.0!)  OK  ← Reality Preservation
[6]  Introspect stock_price: LOW, score=0.313  OK
[7]  Unknown topic: UNKNOWN, uncertain=True  OK  ← Honest "I don't know"
[8]  Blind spots: Weak=prediction(84%), causal(87%), gaps=4  OK
[9]  Can handle weather_forecast: YES, uncertain=False  OK
[10] Competency PREDICTION: 84%, calibrated  OK
[11] Snapshot: competency=83%, accuracy=79%, unknown_topics=4  OK
[12] Health: GREEN, calibration=-0.029 (slightly underconfident)  OK
[13] Learning events: OK
[14] 5 cycles + session end: cycle_count=5  OK
```

---

## Production Connection

```
Cognitive Cycle mein:
  PredictionSystem.validate() completes
      ↓
  metacognition.observe_prediction_outcome(domain, topic, success, confidence)
      → UncertaintyTracker.record_prediction()
      → KnowledgeBoundaryModel.register_encounter()
      → SelfPerformanceMonitor.record_prediction_result()

  LearningSystem._consolidate_candidates() promotes
      ↓
  metacognition.observe_learning_event(domain, topic, was_unknown=False)
      → SelfPerformanceMonitor.record_verified_node()

  Brain says "I don't know" about a topic
      ↓
  metacognition.report_unknown(topic, domain)
      → KnowledgeBoundaryModel.register_unknown()
      → UncertaintyTracker.record_uncertainty()

  Executive checks "Should I proceed with this decision?"
      ↓
  metacognition.introspect(IntrospectionQuery("can_handle", topic))
      → "NO — outside boundary. Escalate."
      → Decision: Don't proceed alone
```

---

## Files Created

| File | Purpose |
|------|---------|
| `systems/metacognition/__init__.py` | Package exports |
| `systems/metacognition/models.py` | All data models |
| `systems/metacognition/uncertainty_tracker.py` | Per-domain calibration |
| `systems/metacognition/knowledge_boundary.py` | Known/unknown topic map |
| `systems/metacognition/engine.py` | Main orchestrator + IntrospectionAPI |

---

*Document Created: 26 July 2026 | Universe #1 Brain — Metacognition System*
