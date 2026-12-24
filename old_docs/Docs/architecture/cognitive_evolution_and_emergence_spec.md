# Universe #1 Brain — Cognitive Evolution, Emotion, Curiosity & Emergent Intelligence Spec (v1.0)

> [!IMPORTANT]
> **Cognitive Philosophy & Zero-Duplication Law:**
> Advanced cognitive traits like **Emotion**, **Creativity**, **Wisdom**, and **Maturity** do not require redundant 15th or 16th subsystems. Instead, they are **Emergent Dynamics** resulting from the mathematical interactions of the 14 frozen cognitive subsystems in `systems/`.

---

## 1. Emotion (Valence & Affective Modulation)

```mermaid
flowchart LR
    A["Sensory Input / Event"] --> B["systems/value/<br/><i>Valence & Risk Rating</i>"]
    B -->|"Valence (+/-) & Arousal"| C["systems/identity/<br/><i>Self Affective Baseline</i>"]
    C -->|"Affective Modulation"| D["systems/attention/<br/><i>Dynamic Salience Weighting</i>"]
    D -->|"Focus Shift"| E["systems/decision/<br/><i>Action Selection</i>"]
```

- **Subsystem Owners:** **`systems/value/`** (Valence & Risk Rating) + **`systems/identity/`** (Self Affective Baseline).
- **Mechanism:** Emotion is a **Bi-Directional Modulation State** (not an isolated box). `systems/value/` computes event *valence* (positive/negative valence score) and *arousal* (intensity). This affective vector modulates `systems/attention/` salience thresholds and `systems/decision/` risk tolerance.

---

## 2. Creativity (Emergent Cognitive Synthesis)

Creativity is an **Emergent Phenomenon** generated across 4 existing subsystems working in concert:

```
                ┌──────────────────────────────────────────────┐
                │ 1. LongTermMemory (systems/long_term_memory) │ ──► Analogical Memory Retrieval
                └──────────────────────┬───────────────────────┘
                                       │
                ┌──────────────────────▼───────────────────────┐
                │ 2. WorldModelSystem (systems/world_model)    │ ──► Novel Graph Recombination
                └──────────────────────┬───────────────────────┘
                                       │
                ┌──────────────────────▼───────────────────────┐
                │ 3. PredictionSystem (systems/prediction)    │ ──► High-Entropy Future Generation
                └──────────────────────┬───────────────────────┘
                                       │
                ┌──────────────────────▼───────────────────────┐
                │ 4. LanguageSystem (systems/language)        │ ──► Conceptual Symbolic Synthesis
                └──────────────────────────────────────────────┘
```

- **No Separate "Creative Subsystem":** Introducing a dedicated "Creative System" would violate architectural simplicity. Creativity emerges when `PredictionSystem` explores non-deterministic, high-entropy state spaces constrained by `ValueSystem` safety bounds.

---

## 3. Curiosity Engine (Novelty-Driven Exploration)

- **Subsystem Owner:** **`systems/attention/`** (`systems/attention/engines/novelty.py`) + **`systems/learning/`**.
- **Brain-Only Location:** Curiosity lives **strictly inside `Brain`**. Runtime and Connector have zero involvement.
- **Mathematical Mechanism:**
  $$\text{Surprise / Novelty} = \|\text{Actual Observation} - \text{Predicted State}\|$$
  When observation deviates from prediction, `NoveltyEngine` emits an intrinsic curiosity reward to `systems/learning/`, driving exploratory cognitive cycle actions.

---

## 4. Wisdom (Emergent High-Horizon Alignment)

Wisdom (Stage 8 of Evolution Lifecycle) is an **Emergent Multi-System Equilibrium**:

$$\text{Wisdom} = \text{Value System (Ethics)} \times \text{LongTermMemory (Episodic Depth)} \times \text{Decision Engine (Long-Horizon Trade-off)}$$

- **Core Module:** `systems/value/tradeoff/analyzer.py` (`TradeoffAnalyzer`).
- **Mechanism:** Wisdom represents the ability to prioritize long-horizon ethical alignment over short-term local gains, leveraging deep episodic memory traces to avoid repeating past historical failures.

---

## 5. Maturity (Quantifiable Cognitive Fitness Metric)

Maturity (Stage 12) is a **Measurable Cognitive Metric** tracked in `self.py` and `systems/executive/health/monitor.py`:

$$\text{Maturity Score} = w_1 \cdot \text{PredictionAccuracy} + w_2 \cdot \text{EpisodicExperienceDepth} + w_3 \cdot \text{ValueAlignmentConsistency} - w_4 \cdot \text{DegradationFrequency}$$

### Metric Components
1. **Prediction Accuracy:** Ratio of accurate world model predictions over time.
2. **Episodic Experience Depth:** Total verified cycle experiences stored in `LongTermMemory`.
3. **Value Alignment Consistency:** Stability of ethical alignment ratings during decision cycles.
4. **Degradation Resilience:** Frequency of circuit-breaker degradation events (lower = higher maturity).

As Maturity increases, `Executive` grants higher autonomous decision bounds to the `Brain`.
