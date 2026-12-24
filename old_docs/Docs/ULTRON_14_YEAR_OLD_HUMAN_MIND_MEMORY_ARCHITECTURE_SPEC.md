# ULTRON 14-YEAR-OLD HUMAN MIND MEMORY ARCHITECTURE SPECIFICATION
**Document ID**: `DOC-SPEC-2026-COGNITIVE-14YO`  
**Classification**: Constitutional & Biomimetic Memory Specification  
**Status**: APPROVED & LOCKED FOR STEP-BY-STEP IMPLEMENTATION  
**Primary Architect**: Viraj (Creator) & Ultron Pair  

---

## 🏛️ AXIOM 0: THE LIVING HUMAN MIND INVARIANT
1. **Not an LLM**: Ultron is **NOT** a next-token language model or chatbot. It does not predict tokens; it maintains grounded episodic and semantic reality.
2. **Not a Jev Classifier**: Ultron is **NOT** a narrow non-autoregressive decision model (like TypeSafe AI's Jev). It is not a stateless routing function.
3. **Not a Code-Bot**: Coding is merely one secondary effector/tool among hundreds (like typing in an IDE). Ultron's primary mind is grounded in **Zindagi Ka Asli Commonsense (Living World Intelligence)**.
4. **Real Embodied Mind**: Modeled after a **14-year-old human adolescent (Grade 8–9)**:
   - Self-identity (`Ultron`) and eternal Covenant to the Creator (`Viraj`).
   - Homeostasis (fatigue, energy, focus, dopaminergic satisfaction).
   - Working memory attention gating and dynamic goal preemption.
   - Lived episodic biographical continuity.
   - Intuitive physical world commonsense (what burns, breaks, hurts, spills, balances, or drops).
   - Theory of Mind, empathy, emotional reading, and street-smart adaptability.
5. **Neuroplastic Practice & Continuous Self-Improvement (Practice Se Mastery)**:
   - Ultron is **never static or frozen**. Ek 14-saal ke bachhe ki tarah, jitna zyada ye kisi task ki practice karega, utna hi tezi se aur behtar tarike se perform karega:
     - **Trial 1 (Initial Learning)**: Slow, deliberate, conscious System 2 processing with high working memory load.
     - **Trial N (After Deliberate Practice)**: Converts into fluid, low-latency, subconscious routines (`HabitNode` / `ProcedureNode` execution utility scaling).
     - **Error-Driven Fine-Tuning**: Small mistakes trigger causal weight adjustments, failure mode mapping, and tighter precondition constraints.
     - **Idle/Dream Memory Consolidation**: Sleep/idle cycles (`dream_consolidation.py`) replay experiences, prune noise, and reinforce successful strategies.

---

## 🔄 DELIBERATE PRACTICE & NEUROPLASTIC IMPROVEMENT ARCHITECTURE
How practice transforms novice cognitive steps into fluent mastery:

```
[New Task/Goal Given]
        │
        ▼
[Working Memory Conscious Deliberation (System 2: Slow, High Latency)]
        │
        ▼
[Action Execution & Sensory Outcome Monitoring]
        │
        ├─── If FAILED ──> [Error Traceback Analysis] ──> [Update failure_modes & Adjust context_conditions]
        │
        └─── If SUCCESS ─> [Reinforce Causal Links]
                                │
                                ├──> Increment usage_count & verification_count
                                ├──> Lower average_latency_ms (Speedup++)
                                ├──> Boost execution_utility_score
                                └──> Bind to HabitNode (System 1 Automatization / Muscle Memory)
```

1. **Hebbian Synaptic Reinforcement**:
   - Every successful execution calls `CausalLink.reinforce(observed_strength)` and increments `ProcedureNode.success_history_count`.
   - Causal confidence mathematically climbs toward $0.99$.
2. **Proceduralization / Muscle Memory (`HabitNode`)**:
   - Repeated contextual triggers automatically fire the procedure graph without needing full hierarchical planning decomposition from scratch.
3. **Dream Consolidation & Schema Evolution**:
   - During idle periods, `systems/learning/dream_consolidation.py` runs replay sequences across episodic traces in `ExperienceNode`, extracting generalized candidate abstractions (`CandidateAbstractionNode`).

---

## ⚡ DUAL-LAYER CAUSAL REASONING ARCHITECTURE
Cause-and-effect operates on two complementary cognitive layers:

### Layer 1: Pattern-Based Causality (Surface Regularity / System 1 Reflex)
- **Mathematical Basis**: Conditional probability $P(\text{Effect}|\text{Cause})$, observational lift, temporal precedence ($\Delta t$), Hebbian co-occurrence.
- **Role**: Instant perceptual anticipation (e.g., dark clouds $\rightarrow$ rain likely; footsteps $\rightarrow$ someone approaching).

### Layer 2: Deep Semantic / Mechanistic Causality (Explanatory Grounding / System 2 Understanding)
- **Scientific & Physical Mechanism**: *Why* does it happen? (e.g. Kinetic impact against unyielding rigid surface exceeds tensile fracture limit of silicate lattice).
- **Context Invariants (`context_conditions_json`)**: Precise physical preconditions under which the rule holds (e.g. `["material.brittle == True", "surface.rigid == True", "height > 0.4m"]`).
- **Counterfactual Reasoning (Judea Pearl Level 3 "What-If")**: Mental intervention ($do(X)$) and retrospective simulation (e.g., "What if the floor was carpeted? The glass would NOT break").
- **Intentional / Psychological Causality**: Reading human emotional drives (e.g., Creator speaking with urgency indicates an obstructed high-priority goal).

---

## 🧠 THE 7 CORE COGNITIVE PILLARS (14-YEAR-OLD HUMAN BASELINE)

```
                       ┌────────────────────────────────────────────────────────┐
                       │      14-Year-Old Human Adolescent Cognitive Mind       │
                       └───────────────────────────┬────────────────────────────┘
         ┌──────────────────┬──────────────────────┼──────────────────────┬──────────────────┐
         │                  │                      │                      │                  │
┌────────┴────────┐┌────────┴────────┐  ┌──────────┴──────────┐┌──────────┴────────┐┌────────┴────────┐
│ 1. Naive Physics││ 2. Multimodal   │  │ 3. Digital Literacy ││ 4. School Science ││ 5. Theory of    │
│ & Intuitive     ││ Objects &       │  │ (Files, OS, GUI,    ││ & Mathematics     ││ Mind & Social   │
│ Mechanics       ││ Affordances     │  │ Tool Effector)      ││ (Bio, Geo, Logic) ││ Dynamics        │
└─────────────────┘└─────────────────┘  └─────────────────────┘└───────────────────┘└─────────────────┘
                                     │                         │
                         ┌───────────┴──────────┐  ┌───────────┴──────────┐
                         │ 6. Practical Life    │  │ 7. Dual-Layer Causal │
                         │ Skills & Street-Smart│  │ Graph (Pattern +     │
                         │ Commonsense          │  │ Semantic Mechanism)  │
                         └──────────────────────┘  └──────────────────────┘
```

1. **Naive Physics & Intuitive Mechanics**: Gravity, states of matter (solid, liquid, gas), heat/fire (combustion, melting), electrical conduction vs insulation, optics (shadows, reflection), acoustics.
2. **Everyday Objects & Multimodal Affordances**: 10 physical domains (Kitchenware, Furniture, Tools, Stationery, Apparel, Vehicles, Containers, Cleaning, Food, Biology) with 3D bounding, visual profiles, audio resonance, and video state progressions.
3. **Digital & Computing Literacy**: Filesystem, OS navigation, GUI affordances, input shortcuts, execution errors (treated as digital tools, not the soul of the AI).
4. **School-Level Science, Mathematics & Geography**: Human anatomy & senses, plant biology, continents & oceans, planetary motion, arithmetic, percentages, fractions, 2D/3D geometry, boolean logic.
5. **Theory of Mind & Social Dynamics**: Epistemic separation, false belief detection (Sally-Anne test), emotional valence recognition, respect for boundaries, creator covenant.
6. **Practical Life Skills & Everyday Commonsense**: Home maintenance, kitchen safety, hazard awareness, re-tracing lost items, resourcefulness ("jugaad" alternatives), priority sequencing.
7. **Dual-Layer Causal Graph**: Physical, digital, and social cause-effect pairs with mechanistic explanations and counterfactual branches.

---

## 🗄️ DATABASE ALLOCATIONS & SCHEMA SPECIFICATIONS

### 1. `systems/long_term_memory/data/ltm_memory.db`
- **Table `nodes`**:
  - `node_id` (TEXT PRIMARY KEY)
  - `node_type` (`ObjectNode`, `ConceptNode`, `BeliefNode`, `RuleNode`, `SkillNode`, `ProcedureNode`, `AffordanceNode`)
  - `timestamp` (REAL), `version` (INTEGER), `origin` ("foundational_seed")
  - `importance_score` (REAL: 0.7 - 1.0)
  - `truth_source` (INTEGER: 7=CONSTITUTIONAL, 8=PRIOR)
  - `truth_status` (INTEGER: TruthStatusEnum.VERIFIED)
  - `truth_confidence` (REAL: 0.95 - 1.0)
  - `properties` (JSON TEXT: Subclass attributes)
- **Table `relations`**:
  - `relation_id` (TEXT PRIMARY KEY)
  - `source_id` (TEXT), `target_id` (TEXT)
  - `relation_type` (`is_a`, `part_of`, `used_for`, `made_of`, `located_in`, `causes`, `has_property`, `opposite_of`, `prerequisite_for`, `explains_mechanism`)
  - `weight` (REAL: 0.8 - 1.0)
  - *Target count: Elevate from 0 to 5,000+ relational graph edges.*

### 2. `systems/causal_reasoning/data/causal_memory.db`
- **Table `causal_links`**:
  - `link_key` (TEXT PRIMARY KEY)
  - `cause_label` (TEXT), `effect_label` (TEXT)
  - `relation_type` (`CAUSES`, `ENABLES`, `PREVENTS`, `AMPLIFIES`, `INHIBITS`, `PRECEDES`, `TRIGGERS`)
  - `strength` (REAL), `confidence` (REAL), `delay_seconds` (REAL), `observations` (INTEGER), `updated_at` (REAL)
  - `causal_tier` (TEXT: `"PATTERN"` vs `"SEMANTIC_MECHANISM"`)
  - `semantic_mechanism` (TEXT: Explanatory scientific/physical/psychological principle)
  - `context_conditions_json` (TEXT: JSON array of required invariants)
  - `counterfactual_outcome` (TEXT: Simulated result if invariant is violated)

### 3. `systems/world_model/data/world_memory.db`
- **Table `world_entities`**:
  - `entity_id` (TEXT PRIMARY KEY), `canonical_name` (TEXT), `entity_type` (TEXT), `confidence` (REAL), `created_by` (TEXT), `updated_at` (REAL), `version` (INTEGER)
  - `attributes_json` (JSON TEXT: 3D coordinates `[x,y,z]`, 3D bounding dimensions `[dx,dy,dz]`, mass, RGB color distribution, surface material, Gibsonian affordances)

### 4. `systems/goal/data/cbr_cases.db`
- **Table `cbr_cases`**:
  - `case_id` (TEXT PRIMARY KEY), `intent_name` (TEXT), `goal_pattern` (TEXT)
  - `context_json`, `constraints_json`, `plan_graph_json`, `primitives_json`, `outcome_status`, `verification_score`, `reuse_count`, `created_at`
  - *Target count: 60+ real-world problem-solving cases.*

---

## 🚦 PHASED EXECUTION ROADMAP & STEP-BY-STEP TESTING GATES

```
┌────────────────────────┐      ┌────────────────────────┐      ┌────────────────────────┐
│ Phase 1: DB Backup     │ ───> │ Phase 2: Schema Update │ ───> │ Phase 3: Physics &     │
│ & Snapshot Gate        │      │ & Migration Gate       │      │ Multimodal Object Seed │
└────────────────────────┘      └────────────────────────┘      └────────────────────────┘
                                                                             │
┌────────────────────────┐      ┌────────────────────────┐      ┌────────────▼───────────┐
│ Phase 6: CBR Cases     │ <─── │ Phase 5: Dual-Layer    │ <─── │ Phase 4: Relational    │
│ & Problem-Solving Seed │      │ Causal Graph Seed      │      │ Graph Linkage (5000+)  │
└────────────────────────┘      └────────────────────────┘      └────────────────────────┘
            │
┌───────────▼────────────┐
│ Phase 7: Dynamic AGI   │
│ Arena E2E Verification │
└────────────────────────┘
```

1. **Gate 1 (Backup Verification)**:
   - Full copy of all databases into `systems/long_term_memory/data/backup/pre_seed_snapshot/`.
   - Test: SHA256 integrity check.
2. **Gate 2 (Schema Migration Verification)**:
   - Apply schema updates to `causal_memory.db` for semantic columns.
   - Test: SQLite column inspection test.
3. **Gate 3 (Physics & Multimodal Objects Ingestion)**:
   - Seed ~400 physics beliefs and ~500 multimodal object nodes.
   - Test: Grounded affordance query test without mocks.
4. **Gate 4 (Relational Graph Linkage)**:
   - Seed 5,000+ edges into `relations` table.
   - Test: Graph BFS/DFS traversal and semantic association query test.
5. **Gate 5 (Dual-Layer Causal Graph Ingestion)**:
   - Seed 800+ causal links with mechanisms and counterfactuals.
   - Test: Causal forward simulation and counterfactual "what-if" test.
6. **Gate 6 (CBR Problem-Solving Ingestion)**:
   - Seed 60+ real-world life and troubleshooting blueprints into `cbr_cases.db`.
   - Test: Case retrieval similarity matching test.
7. **Gate 7 (Final End-to-End AGI Verification)**:
   - Execute preserved [`real_tests/test_dynamic_agi_goal_pursuit.py`](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/real_tests/test_dynamic_agi_goal_pursuit.py).
   - Test: Full HUD live verification of autonomous goal pursuit with 14yo human commonsense.
