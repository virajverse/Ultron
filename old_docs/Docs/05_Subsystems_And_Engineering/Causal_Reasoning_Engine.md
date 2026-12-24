# Causal Reasoning Engine — Universe #1 Brain

**Subsystem:** Causal Reasoning (Phase NEW — was 0%)
**Version:** 1.0.0
**Files:** `systems/causal_reasoning/`

---

## 🧠 Human Analogy — Anticipation vs. Reaction

### Bina Causal Reasoning ke (Pehle):
```
Event: "Task fail hua"
Brain: "React karo! Retry karo!"
       ← Sirf react karta hai, anticipate nahi karta
```

### Causal Reasoning ke Baad (Ab):
```
Event: "Main ye action lene wala hun"
Brain: "Ruko, pehle sochte hain..."
       → "Ye action liya → failure ho sakti hai (0.65)"
       → "Failure se reduced_confidence (0.65)"
       → "reduced_confidence se poor_decision_quality (0.55)"
       → "Chain total: 0.65×0.65×0.55 = 0.23 — risky!"
       ← ANTICIPATE karta hai, PEHLE sochta hai
```

**Yahi difference hai react aur anticipate mein.**

---

## Architecture

```
CausalReasoningEngine
├── CausalGraph (internal directed weighted graph)
│   ├── Forward adjacency: cause → [CausalLink, ...]
│   ├── Reverse index: effect → Set[cause]
│   └── Link index: "A→B:CAUSES" → CausalLink (deduplication)
│
├── Bootstrap Priors (14 universal causal patterns)
│   ├── sleep_deprivation → reduced_attention (0.92)
│   ├── task_failure → reduced_confidence (0.65)
│   ├── prediction_error → learning_signal (0.95)
│   └── ... (14 total)
│
├── observe_outcome()  ← Learning input (after every action cycle)
├── predict_effects()  ← Anticipation (before action / during planning)
├── explain_cause()    ← Backward reasoning ("why did X happen?")
├── learn_from_prediction_error()  ← Closed-loop learning
└── run_maintenance()  ← Time decay + pruning (during sleep cycle)
```

---

## CausalLink — The Basic Unit

```python
CausalLink(
    cause_label="rain",
    effect_label="traffic_slow",
    relation_type=CausalRelationType.CAUSES,
    strength=0.85,      # How reliably rain → slow traffic
    confidence=0.72,    # How sure are we this link is real
    delay_seconds=300,  # Traffic slows ~5 min after rain starts
    observations=12     # Seen this pattern 12 times
)
```

**Human Analogy:** Insaan ke dimag ka ek "agar-toh" note:
"Agar baarish hogi (cause), toh traffic slow hoga (effect) — 85% chance, 12 baar dekha hai"

---

## CausalRelationType — 7 Types of Causal Relationships

| Type | Human Example | When |
|------|--------------|------|
| `CAUSES` | Baarish → geeli sadak | Direct causation |
| `ENABLES` | Practice → skill possible | Necessary condition |
| `PREVENTS` | Helmet → injury prevented | Blocking effect |
| `AMPLIFIES` | Exercise → stronger mood | Makes more likely/stronger |
| `INHIBITS` | Stress → creativity down | Makes less likely |
| `PRECEDES` | Thunder precedes rain | Temporal correlation |
| `TRIGGERS` | Alarm → wake up | Discrete trigger event |

---

## CausalStrengthEnum — 5 Strength Levels

| Level | Range | Human Meaning |
|-------|-------|---------------|
| `DEFINITE` | >0.90 | "Hamesha hota hai" |
| `STRONG` | 0.70–0.90 | "Zyaadatar hota hai" |
| `MODERATE` | 0.40–0.70 | "Aksar hota hai" |
| `WEAK` | 0.15–0.40 | "Kabhi kabhi hota hai" |
| `SPECULATIVE` | <0.15 | "Shayad hota ho" |

---

## Predict Effects — Forward Reasoning

```python
query = CausalQuery(trigger="task_failure", max_depth=2, min_strength=0.15)
prediction = engine.predict_effects(query)

# Output:
prediction.predicted_effects = [
    ("reduced_confidence", 0.65, CAUSES),      # Direct (depth=1)
    ("strategy_change_required", 0.53, CAUSES), # Via repeated_failure (depth=2)
]
prediction.dominant_effect = "reduced_confidence"

# Also returns causal chains:
prediction.causal_chains[0].description = "task_failure→reduced_confidence"
prediction.causal_chains[1].description = "task_failure→repeated_failure→strategy_change_required"
```

**Human Analogy:** Jaise chess player 3 moves aage sochta hai — Brain bhi
"agar ye action → toh A, toh B, toh C" — multi-step anticipation.

---

## Learn From Outcomes — Closed Loop

```
Action Cycle:
  1. Executive decides: action_type="navigate"
  2. Action executes
  3. Outcome: success=False, error_code="OBSTACLE"
  4. LearningSystem calls: engine.observe_action_outcome("navigate", success=False)
  5. CausalGraph records: navigate → task_failure (strength=0.80)
                          task_failure → strategy_change_required (reinforced)
  6. Next time "navigate" is considered:
     predict_effects("navigate") → "task_failure" predicted!
     Brain can now ANTICIPATE before acting.
```

---

## Hebbian Reinforcement — Baar Baar Dekhna = Stronger Belief

```python
# First observation: strength=0.85
link = engine.observe_outcome('rain', 'traffic_slow', observed_strength=0.85)
# link.strength = 0.85, observations=1

# Second observation: strength=0.90
link = engine.observe_outcome('rain', 'traffic_slow', observed_strength=0.90)
# EMA update: 0.80 × 0.85 + 0.20 × 0.90 = 0.86
# link.strength = 0.86, observations=2, confidence += 0.02

# After 10 observations: strength approaches 0.88, confidence → 0.68
```

**Human Analogy:** Jaise bar bar kuch dekhna se dimag ka "model" strong hota jaata hai.
Ek baar ka experience = weak belief. 10 baar = strong belief.

---

## Time Decay — Purani Yaadein Dhundhli Hoti Hain

```python
# During sleep/maintenance cycle:
pruned = engine.run_maintenance()
# Rarely activated links strength -= 0.001 × (hours_since_last_activation)
# Links below 0.05 strength → permanently removed

# Human analogy: "Usse mila tha bahut saal pehle" → weak causal memory
# vs "Roz dekh raha hun" → strong causal memory
```

---

## Integration Points (Where This Connects)

```
WorldModel ──────────────────────→ observe_outcome() [entity changes]
LearningSystem._apply_result() ──→ observe_action_outcome() [per cycle]
PredictionSystem ────────────────→ predict_effects() [enriches predictions]
Executive (planning) ────────────→ predict_effects() [before action approval]
SleepCycle ──────────────────────→ run_maintenance() [decay + pruning]
```

---

## Live Test Results (26 July 2026)

```
BOOTSTRAP LINKS: 14
Effects of task_failure: [('reduced_confidence', 0.65)]
Dominant: reduced_confidence ✅

After observing: rain → traffic_slow (0.85), rain → wet_roads (0.98)
Effects of rain: ['wet_roads', 'traffic_slow'] ✅
Causes of traffic_slow: [('rain', 0.85)] ✅
Chains found: 2 ✅
Final graph: 17 links, avg_strength=0.784 ✅
```

---

## Files Created

| File | Purpose |
|------|---------|
| `systems/causal_reasoning/__init__.py` | Package exports |
| `systems/causal_reasoning/models.py` | CausalLink, CausalChain, CausalPrediction, etc. |
| `systems/causal_reasoning/graph.py` | CausalGraph — directed weighted graph |
| `systems/causal_reasoning/engine.py` | CausalReasoningEngine — main orchestrator |

---

*Document Created: 26 July 2026 | Universe #1 Brain — Causal Reasoning Engine*
