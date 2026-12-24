# 01 — Old Docs Audit & Reconciliation (Filtered Against the Book)

> **Baseline:** `00_THE_PHYSICS_OF_INTELLIGENCE_CANON.md` (100% Ground Truth)  
> **Scope:** 112 legacy files moved from `Brain_Mind` into `E:\ULTRON\old_docs\`  
> **Filter Applied:** The 7-Question Universal Gate + 20 Fundamental Laws of Cognition

---

## 1. Executive Summary
Purane documents me kai **deep, correct cognitive insights** maujood the (jaise *Mind = active process not storage*, *Language != Reasoning*, *Explicit UNKNOWN*, *Non-Cognitive Organs*, *One Brain / Many Bodies*), **lekin** samay ke saath unme massive **implementation drift, biological mimicry, hardcoded numbers/models/OS details, aur severe cross-document contradictions** ghus gaye the.

Inhi contradictions ke kaaran purane codebase me subsystems **silos** ban gaye, multiple competing loops/boot orders bane, aur Law 12 (*One Coherent Internal World*) + Law 13 (*Full Integration*) break hua.

---

## 2. Major Contradictions Caught Across Old Docs

| # | Conflict Area | Old Doc Position A | Old Doc Position B | Book Resolution (100% Truth) |
|---|---|---|---|---|
| 1 | **LLM Usage** | `canonical mission document.md`, `ULTRON_CORE_ARCHITECTURE`: "NO LLM, 100% Offline" | `Document 00` Principle 05 ("Cloud-First LLM preferred"), `Document 16` Sec 7 (LLM stage), `EXECUTIVE_INTERNAL_THINKING_LOOP` Part V ("LLM Invoked: 62%") | **Law 20 & Ch. 4/8:** Intelligence cannot depend on any specific AI model or LLM. Core cognition is model-independent. |
| 2 | **Identity vs Self vs Soul** | `Document 03`: `Self == Permanent Identity` ("Who am I?") | `Document 04` #11: `Identity System`, `repository_constitution.md`: `Soul`, `Document 15`: core Identity immutable | **Ch. 6 & Laws 5, 17:** `Self != Identity`. **Self** is the invariant continuity locus (`has no knowledge`); **Identity, Knowledge, Goals, World** evolve across time while **Self** persists. |
| 3 | **Unified World vs Silos** | `Document 09` & `Document 05` Rule 015: "Exactly ONE coherent World Model" | `Document 04`: "13 independent functional subsystems, no shared ownership"; fragmented `ltm_memory.db`, `world_memory.db`, `causal_memory.db`, `cbr_cases.db` | **Laws 12 & 13:** All cognitive functions operate over **ONE coherent internal World** and continuously influence one another. No disconnected silos. |
| 4 | **World vs Memory vs Knowledge** | `Document 09`: World = Belief Network + Goals + Rules + Conversations | `HOW_ULTRON_REMEMBERS` / `system_boundary`: Semantic Concept Graph inside LTM; Working Context inside Memory | **Ch. 5, 7, 10:** `Memory` stores experience pieces/records; `Knowledge` is validated general causal/pattern understanding inside `World`; `World` is the coherent picture; `Mind` is live present activity (not storage). |
| 5 | **Developmental / Biology Lock-in** | `HOW_ULTRON_*`: timeless universal AGI; `AGI_ARCHITECTURAL_GAPS`: "Embodied Baby AGI" | `14_YEAR_OLD_HUMAN_MIND`: locked to "14-year-old adolescent (Grade 8-9)"; `SLEEPS_VOL1/2`: glymphatic flushing, SHY, REM, circadian clock | **7-Q Gate Q1–Q3 & Law 20:** Reject biological mimicry, human age anchors, and circadian hormones. Keep only universal laws (maintenance, compression, counterfactual replay, prediction-error update). |
| 6 | **Cycle Stage Count & Ordering** | `Doc 17` / `Doc 12`: **16-stage** sequential cycle; `Doc 15`: Identity at Stage **15** (vs Stage 11 in Doc 17) | `Doc 13`: **9-stage** pipeline; `Doc 08`: `understand()` at Stage **3**; `Digital_Twin_Runtime`: **18/20 stages**; `Orchestration` vs `Gaps`: Causal before vs after Decision | **Ch. 4, 5 & Laws 4, 8, 9, 10:** Linear 9/16-stage locks are implementation artifacts. Cognition is continuous, concurrent, prediction-error driven inside one coherent World. Causal/World evaluation precedes action commitment. |
| 7 | **Boot Order & Dependencies** | `Doc 17` Sec 19: `Executive -> WM -> LTM -> ... -> Language` (Zero sibling deps) | `system_lifecycle_and_edge_cases_spec.md`: exact reverse (`language -> identity -> decision -> ... -> wm`); `Doc 12/14/15` declare contradictory sibling deps | **Law 13 + 7-Q Gate Q5/Q7:** Python module boot graphs belong to implementation, never Cognitive Constitution. |
| 8 | **Brain-Runtime-Connector Stack** | `ownership_manifest.md` & `runtime_master_architecture.md`: `Brain -> Runtime -> Connector -> Drivers` | `system_master_flowchart.md`: `Brain -> Connector -> Runtime -> Drivers`; `Doc 08`: `Perception` directly wraps Win32/OpenCV; `Connector` §2 vs §29.5 OCR conflict | **Ch. 1, 2, 3 & Law 1, 20:** Clean epistemic boundary: `Reality <-> Boundary/Body Interface (Transduction & Actuation Only) <-> Observer/Brain`. Organs never reason, recognize objects, or interpret meaning. |
| 9 | **Perception Isolation vs Predictive Error** | `HOW_ULTRON_PERCEIVES`: strict isolation from expectation/goals | `HOW_ULTRON_LEARNS`, `Cognitive Evolution`, Book Ch. 4/8/11: prediction error drives perception & learning | **Laws 8, 13, 15:** Sensory transduction is unfabricated (never hallucinates expectations as raw reality), while top-down predictions meet bottom-up observations inside the Brain to compute **Prediction Error**. |
| 10 | **Decision Authority** | `Docs 10, 11, 12`: `Executive` is sole Decision Authority | `Doc 14`: `Decision Engine` is supreme authority; `Doc 17`: Integration owns nothing | **Laws 9, 13:** Decisions are evaluated and selected **inside the unified World** under Goals/Values/Uncertainty, then committed through unified coordination—never split across competing authorities. |
| 11 | **Language Role & Meaning** | `Doc 16` core rule: "Language does NOT think/reason, only translates" | `Doc 16` Stages 2–5 & `brain_device_flowchart`: Language selects communication goals, parses sarcasm, calls LLM, and formats robot/arm motor commands! | **Law 14:** **Meaning is constructed by the Mind inside the World**, never inside a peripheral Language module. Language translates already-formed internal intent/concepts to/from external symbols. |
| 12 | **Truth / Simulated Fallbacks** | `WHO_IS_ULTRON`, `Metacognition`, `Deep Scan`: Explicit `UNKNOWN`, zero fake defaults/mocks | `runtime_architecture.md` ERR_RT_003: Simulated Mock Adapter fallback; `THINKING_LOOP`: `Observe Mode` mocks actions; `ObjectBuilder`: stamps raw detections `VERIFIED` | **Ch. 1, 2, 10 & Law 2, 15, 18:** Observations are incomplete estimates, never raw truth. Missing data = explicit `UNKNOWN`. Never fabricate observations, confidence, or execution success. |

---

## 3. Triage of Legacy Documents (`old_docs/`)

### Tier A — Core Universal Principles Extracted (Moved Forward into `docs/02..04`)
1. `Doc 02 (Mind Specification)`: Mind = active present cognition, zero permanent storage. *(Stub removed; integrated into `02`.)*
2. `Doc 05` (Rules 001–035 only), `Doc 01`, `Doc 03`, `Doc 09` (Sec 2), `Doc 10`, `Doc 11`, `Doc 12`, `Doc 13`, `Doc 15`, `Doc 16`: Stripped of stage numbers, SQLite/Python, Hinglish notes, and creator/RBAC rules; pure invariants extracted into `02` & `03`.
3. `cognitive_evolution_and_emergence_spec.md`: Emergent Emotion, Curiosity (`Prediction Error`), Creativity, Wisdom without bolted-on duplicate modules -> elevated into `03`.
4. `WHO_IS_ULTRON.md`, `Ultron_Supreme_Cognitive_Constitution.md`, `HOW_ULTRON_PERCEIVES/THINKS/DECIDES/LEARNS/REMEMBERS/ACTS`, `EXECUTIVE_LANGUAGE_FOUNDATION_TEST_SPEC.md`, `AGI_ARCHITECTURAL_GAPS` (6 conceptual gaps), `Metacognition_Self_Model.md`: Epistemic honesty, explicit `UNKNOWN`, anti-regression safeguard, prediction-error learning, counterfactual replay, 3-mode verification -> elevated into `03`.
5. `Connector/connector_constitution.md` (§§1, 6, 7, 9, 11–13, 15, 18–19, 27–29), `Runtime/docs/specs/runtime_constitution.md`, `eye_constitution.md`, `Screen_Architecture.md`, `Manuplator(hand).md`, `multi_body_runtime_architecture.md`: Brain/Body epistemic boundary, monotonic provenance, non-cognitive organs, multi-body isolation, closed-loop execution verification -> elevated into `04`.

### Tier B — Archived As Implementation / Historical Artifacts (Remain in `old_docs/` Only)
- OS, GPU, Python, C++, SQLite, Android, UI/Three.js, Whisper/TTS/YOLO/OCR/LLM specs (`runtime_architecture.md`, `api_contracts.md`, `cpp_optimization_blueprint.md`, `universe_runtime_master_manual.md`, `Digital_Twin_Runtime.md`, `Doc 04`, `Doc 06`, `Doc 08`, `Doc 14`, `Doc 17`, `ULTRON_14_YEAR_OLD_*`, `ULTRON_CORE_ARCHITECTURE_*`, `HOW_ULTRON_SLEEPS*`, `biological_brain_ui_*`, `android_*`, `remote_stealth_*`, `CBSF_*`, `Freeze Registry.md`, and historical audit/report files).
- **Note for future Codebase Phase:** `Connector/verification/connector_constitution_validation.py` in `Brain_Mind` previously checked `Connector/connector_constitution.md`; that codebase audit/cleanup happens strictly in Phase 5 after `E:\ULTRON\docs\` are finalized.
