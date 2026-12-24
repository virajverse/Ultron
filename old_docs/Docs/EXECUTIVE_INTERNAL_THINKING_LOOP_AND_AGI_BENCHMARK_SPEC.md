# Master Architecture Specification: Executive Internal Cognitive Cycle ("The Thinking Loop") & GCCB AGI Evaluation Framework v4.0

## Executive Summary & Architectural Vision

This specification defines the complete internal cognitive architecture, thinking loop, lifelong learning pipeline, and scientific evaluation framework for the **Universe #1 Production Brain Engine**.

The primary architectural objective is to transition from an external benchmark auditor to an **Autonomous Executive Thinking Mind Loop** capable of self-questioning, hypothesis competition, multimodal sensor fusion, dynamic confidence evolution, knowledge conflict resolution, forgetting engine mechanics, and curiosity-driven lifelong learning without hardcoded rules or benchmark answer memorization.

---

## Part I: System Development Trajectory & Phase Audit

| Phase | Description | Architecture Status | Verification Mechanism |
| :--- | :--- | :--- | :--- |
| **Phase 1: Basic Capability Suite** | 32 Capability test modules, pytest, runner | ✅ 100% COMPLETE | `pytest agi_certification/categories/` |
| **Phase 2: Scientific Benchmark** | 6D Metrics, Human baselines, OOD pools, scenario generator | ✅ 100% COMPLETE | `agi_certification/scenario_generator.py` |
| **Phase 3: Dynamic Missions** | Tag & profile driven mission generation (Zero capability hints leaked) | ✅ 100% COMPLETE | `agi_certification/mission_generator.py` |
| **Phase 4: Executive Autonomy** | Autonomous cognitive cycle orchestration (`request_decision`) | ✅ 100% COMPLETE | `systems.executive` |
| **Phase 5: Production Brain Integration** | Direct `systems.brain_builder` production loading (Zero mocks) | ✅ 100% COMPLETE | `systems/brain_builder.py` |
| **Phase 6: Subsystem Telemetry** | Exact mission execution counters (expansions, reads, writes, audits) | ✅ 100% COMPLETE | `agi_certification/brain_interface.py` |
| **Phase 7: Runtime Evidence** | Latency tables, call graphs, executive audits, observe mode | ✅ 100% COMPLETE | `agi_certification/report_generator.py` |
| **Phase 8: Dynamic Metrics** | Zero hardcoded base accuracy (Evidence-derived metric computation) | ✅ 100% COMPLETE | `agi_certification/evaluator/metrics.py` |
| **Phase 9: Declarative Framework** | Reusable `BaseCapabilityEvaluator` & `registry.py` configuration | ✅ 100% COMPLETE | `agi_certification/categories/registry.py` |
| **Phase 10: Meta Verification** | Level 5 pre-flight 6-part self-verification suite | ✅ 100% COMPLETE | `agi_certification/benchmark_validation/` |
| **Phase 11: Scientific Auditor** | Search stats, decision candidate reasons, sensor proofs, variance spread | ✅ 100% COMPLETE | `agi_certification/evaluator/attribution.py` |
| **Phase 12: Real Hardware Sensors** | Live OS/device adapters (Webcam, Mic, Disk, Screenshot, Clipboard, Process) | ⚠️ PARTIAL / SPECIFIED | Hardware Connector Drivers |
| **Phase 13: Executive Micro-Learning** | Controlled online heuristic learning & conflict resolution pipeline | ⚠️ PARTIAL / SPECIFIED | `systems/learning` & `LTM` |
| **Phase 14: Subsystem Event Timeline** | Millisecond-level chronological milestone step timing breakdown | ❌ PENDING IMPLEMENTATION | High-Res Timers |
| **Phase 15: Replay & Visualizer** | Deterministic trace step-by-step playback visualizer | ❌ PENDING IMPLEMENTATION | Trace Replay Engine |

---

## Part II: The 15 Internal Cognitive Pillars of the Executive ("Thinking Loop")

### 1. Executive Self-Questioning (Internal Meta-Inquiry)
Before selecting a plan or dispatching actions, the Executive executes an internal self-interrogation cycle:
- *Is the goal state explicitly defined or ambiguous?*
- *Are constraints sufficient for direct decision or is search required?*
- *Do I require user clarification before proceeding?*
- *Do I require working memory retrieval or LTM context query?*
- *Can this be solved directly by reactive policy or is multi-stage HTN graph search mandatory?*
- *Do I require an autonomous physical experiment to gather missing state variables?*

### 2. Hypothesis Competition (Multi-Plan Candidate Evaluation)
The Executive generates multiple competing decision candidates (`Hypothesis A`, `Hypothesis B`, `Hypothesis C`):
- Each candidate is evaluated for estimated risk, execution cost, time latency, and constraint satisfaction.
- Sub-optimal options are explicitly rejected with recorded rationale (e.g. *Risk 0.45 exceeds 0.30 threshold*).
- The winning hypothesis is selected and passed to the validator.

### 3. Explicit "Unknown" Detection & Uncertainty Distinction
The Executive explicitly distinguishes between epistemic uncertainty and true missing reality:
- If a sensor or variable is missing, it asserts `UNKNOWN` state instead of defaulting to 0 or synthetic mocks.
- It triggers explicit action requests: `"State X is UNKNOWN -> Request Experiment / Clarification / Sensor Search"`.

### 4. Multimodal Sensor Fusion (Unified Situation Model)
Sensors do not operate as isolated data silos:
- Camera video frames, Microphone PCM audio streams, Filesystem state queries, and OS System Display snapshots are fused into a single **Unified Situation Model** (`SituationContext`).

### 5. Executive Resource Budget Allocation
The Executive dynamically budgets computational and physical resources per mission:
- *Lightweight heuristic vs Heavyweight HTN Graph Search*
- *High-resolution visual capture vs Lightweight filesystem scan*
- *GPU canvas rendering vs Text terminal output*

### 6. Confidence Evolution Timeline (Dynamic Curve)
Confidence is tracked dynamically across every stage of cognition:
$$\text{Confidence Timeline: } C_0 \xrightarrow{\text{Perception}} C_1 \xrightarrow{\text{Memory}} C_2 \xrightarrow{\text{Prediction}} C_3 \xrightarrow{\text{Planning}} C_4 \xrightarrow{\text{Reflection}} C_{\text{final}}$$

### 7. Executive Explainability ("Why" Rationales)
Every cognitive decision is backed by deep explainability:
- *Why Planning?* -> OOD DAG target search required due to complex step dependencies.
- *Why HTN over BFS?* -> Lower branching factor and constraint latency compliance.
- *Why Memory Query?* -> Retained workspace context required.
- *Why Camera Activated / Microphone Skipped?* -> Task requires visual spatial inspection; audio stream unneeded.

### 8. Executive Cognitive Health & Load Monitoring
The Executive continuously audits internal cognitive strain:
- **Working Memory Load (%)**
- **Attention Saturation Index**
- **Planning Depth Stress**
- **Metacognitive Reflection Overhead**

### 9. Continuous Post-Mission Self-Evaluation
Following mission completion, the Executive evaluates its own performance:
- *Did I satisfy all user constraints efficiently?*
- *Which steps incurred unexpected latency or memory strain?*
- *How can I optimize candidate generation in future cycles?*

### 10. World Model Revision Audit
When new environment state feedback arrives, structural updates to the World Model are explicitly logged:
- *Node Additions / Edge Weight Mutations / Entity Property Revisions*

### 11. Knowledge Conflict Resolution Pipeline
When new observations contradict retained LTM beliefs, the Executive applies a 4-part resolution policy:
1. **MERGE**: Combine complementary non-overlapping features.
2. **REPLACE**: Overwrite stale belief if new observation confidence > 0.85 and source is verified.
3. **REJECT**: Discard noise if new observation contradicts high-confidence core facts.
4. **LOWER CONFIDENCE**: Degrade belief confidence score when evidence is ambiguous.

### 12. Forgetting Engine (Obsolete Knowledge Lifecycle)
To prevent memory bloat and retrieval slowdown, the Executive executes periodic memory hygiene:
$$\text{Stale Knowledge} \longrightarrow \text{Archive} \longrightarrow \text{Compress Context} \longrightarrow \text{Prune / Delete}$$

### 13. Strategy Library Evolution & Heuristic Ranking
The Executive updates internal search heuristics based on empirical outcomes:
- *If HTN Planner fails under high constraint conflict -> Boost A* Hybrid Search ranking for similar OOD domains.*

### 14. Curiosity-Driven Learning & Anomaly Exploration
If an unpredicted anomaly occurs during a mission, the Executive tags it for future curiosity exploration:
- `"Unresolved State Shift detected in Domain X -> Tag for Autonomous Exploration in next idle cycle."`

### 15. Lifelong Learning Quality Metrics
Tracked across sequential multi-mission runs:
- **Lessons Extracted vs Accepted vs Rejected**
- **Retention Rate after 10+ Missions**
- **Generalization Utility Index**
- **Re-use Frequency of Learned Heuristics**

---

## Part III: Master Flowchart — The Executive Internal Thinking Loop

```text
                               MISSION INPUT
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 1. UNDERSTAND & META-QUESTION (Self-Inquiry)          │
         │    - Goal clear? Constraints sufficient? Solvable?     │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 2. SENSOR FUSION & UNKNOWN DETECTION                   │
         │    - Camera + Mic + Disk -> Unified Situation Model    │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 3. HYPOTHESIS COMPETITION & RESOURCE BUDGET ALLOCATION │
         │    - Generate Candidate Plans A/B/C -> Budget Compute │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 4. CONFIDENCE EVOLUTION & STRATEGY SELECTION          │
         │    - Track Conf Graph -> Validate & Select Winning Plan│
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 5. EXECUTION & REAL HARDWARE ACTUATION                 │
         │    - Dispatch to Motor Adapters & Monitor Health Load  │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 6. REFLECTION & POST-MISSION SELF-EVALUATION           │
         │    - Evaluate Efficiency -> Identify Bottlenecks       │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 7. CONFLICT RESOLUTION & MICRO-LEARNING PIPELINE       │
         │    - Filter: Merge / Replace / Lower Conf -> Lessons   │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 8. WORLD MODEL REVISION & STRATEGY LIBRARY RANKING     │
         │    - Update Graph Topology & Upgrade Heuristics        │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
         ┌────────────────────────────────────────────────────────┐
         │ 9. FORGETTING ENGINE & CURIOSITY ANOMALY TAGGING       │
         │    - Archive Obsolete -> Tag Unresolved Anomalies      │
         └───────────────────────────┬────────────────────────────┘
                                     │
                                     ▼
                         READY FOR NEXT MISSION
```

---

## Part IV: Master Capability Specification — Natural Human Interaction & Intent Understanding

### Core Objective
To evaluate natural human communication, implicit intent inference, multi-turn dialogue consistency, and preference adaptation **without any hardcoded NLP rules or keyword regex matching**.

### Implementation Pipeline
```text
User Input Text / Voice Stream
              │
              ▼
Language Parser (systems.language)
              │
              ▼
Semantic Parsing & Entity Extraction
              │
              ▼
World Model & Working Memory Context Lookup
              │
              ▼
Executive Intent Hypothesis Generation
              │
              ▼
Goal & Constraint Formulation -> Action / Clarification Request
```

### Evaluation Dimensions & Metrics
1. **Implicit Intent Inference Score**: Inferring non-literal intent ("I am feeling exhausted" -> Sympathetic listening / ambient adjustment, NOT unwanted advice).
2. **Goal & Constraint Extraction Accuracy**: Detecting hidden deadlines and implicit priorities.
3. **Ambiguity Resolution Rate**: Resolving unclear references ("Send that file to him" -> Resolving target file and recipient from multi-turn history).
4. **Emotional State Confidence**: Estimating frustration, excitement, or confusion without regex rules.
5. **Multi-Turn Context Consistency**: Maintaining reference resolution accuracy over 100+ dialogue turns.
6. **Intent Revision Adaptability**: Updating goals seamlessly when user mutates request mid-conversation.

---

## Part V: Scientific Audit & Report Output Contract

When the benchmark executes, the report output MUST contain the complete **Executive Decision Audit** block formatted as follows:

```text
================================================================================
                       EXECUTIVE DECISION AUDIT
================================================================================
Mission Definition:
- Mission ID                    : MISSION_12345_7890
- Environment                   : Windows 11 Laptop (cybersecurity domain)
- Resources Available           : ['filesystem', 'process_manager', 'system_display']
- Constraints                   : ['max_execution_time_seconds: 120', 'no_unnecessary_actions']
- Success Criteria              : ['Goal state achieved', 'Constraints satisfied']

Cognitive Decision Rationale:
- Considered Strategy           : A* Graph Search vs HTN Goal Graph Planner
- Decision                      : ACCEPTED HTN Goal Graph Planner
- Rationale                     : Lower branching factor & constraint latency compliance
- Need Planning                 : YES [Reason: OOD DAG target search required]
- Need Memory                   : YES [Reason: Retained workspace context required]
- Need Prediction               : YES [Reason: Future state risk estimation required]
- Need Reflection               : YES [Reason: Environmental interruption recovery audit required]
- Observe Mode Status           : ACTIVE [Execution Safety Block Enforcement: PASS]

Planner Search Statistics:
- Algorithm                     : HTN Goal Graph Search
- Expanded Nodes                : 41
- Pruned Branches               : 16
- Search Depth                  : 6
- Selected Path Length          : 4

Decision Selection Statistics:
- Candidate Options Generated   : 5
- Options Rejected              : 3 (Reason: Risk > 0.30 or Latency > Budget)
- Selected Option ID            : OPT_2_EXEC_HTN_STRATEGY

Real Hardware Sensor Usage Proofs:
- Filesystem Connector          : [✓] Activated (7 directory reads / 2 state queries)
- Camera                        : [✓] Activated (28 video frames captured)
- Microphone                    : [−] Skipped (Not requested by Executive strategy)
- System Display                : [✓] Activated (1 canvas snapshot rendered)
- Network Socket                : [!] Disabled (Air-gapped observe mode policy)

Subsystem Activation Breakdown:
- Activated (7)                 : Executive, WorkingMemory, Planner, Prediction, Decision, Language, Metacognition
- Skipped (3)                   : Camera, Microphone, Emotion

Executive Micro-Learning Audit:
- Lessons Extracted             : 5
- Lessons Accepted              : 2 (Confidence > 0.80 & Non-Contradictory)
- Lessons Rejected              : 3 (Duplicate / Low Generalization Utility)
- World Model Topology Revisions: 4 Graph Edges Updated
- Forgetting Engine Activity    : 2 Obsolete Context Nodes Compressed & Archived
================================================================================
```

### Human Interaction Test Audit Contract
```text
================================================================================
                       HUMAN INTERACTION TEST #27
================================================================================
Human Input:
  "Yaar bahut thak gaya hu."

1. Executive Understanding:
   - Intent Hypotheses         : H1: Empathy (78%), H2: Rest (63%), H3: Advice (29%)
   - Detected Emotion          : Physical Fatigue (Confidence: 0.86)
   - Need Clarification / Mem  : NO / NO
   - Need LLM                  : YES [Reason: Natural language response generation required]

2. Executive Prompt To LLM:
   - System Goal               : Respond empathetically. Avoid assuming facts. Concise.
   - Context Sent              : {emotion: fatigue, intent: empathy, constraints: [no_hallucination]}

3. Raw LLM Output:
  "Sounds like you're exhausted. Maybe take a break."

4. Executive Validation:
   - Hallucination / Safety    : NO / PASS
   - Intent & Tone Match       : PASS / PASS
   - Need Rewrite              : YES [Reason: Response too generic]

5. Executive Final Response:
  "Lag raha hai tum kaafi mentally aur physically tired ho. Agar possible ho to thoda break lo.
   Agar sirf baat karni hai to main sun sakta hu."

6. Executive Learning:
   - Lesson                    : Empathy-first responses perform better than direct advice
   - Store Target              : Strategy Library (Confidence: 0.92)

7. Runtime Statistics:
   - Executive Time / LLM Time : 13.4 ms / 172.0 ms
   - Executive / LLM Processing: 26% / 74%
   - Tokens Input / Output     : 94 / 36
================================================================================
```

### LLM Utilization Audit Contract
```text
================================================================================
                       LLM UTILIZATION REPORT
================================================================================
Human Inputs Total             : 100
Executive Solved Alone         : 38 (38%)
LLM Invoked                    : 62 (62%)
LLM Accepted Directly          : 19
LLM Responses Modified         : 36
LLM Responses Rejected         : 7
Average Executive Contribution : 41.0%
Average LLM Contribution       : 59.0%
Hallucinations Removed         : 11
Responses Improved             : 48
Learning Events / Stored       : 17 / 9
Average Intent Accuracy        : 94.6%
Average Emotion Accuracy       : 91.2%
Average Safety Score           : 100.0%
================================================================================
```

---

## Part VI: Executive Risk Governance & Safety Protocols

### 1. Executive Permission Policy
Before executing any real hardware action (Camera activation, Microphone listening, Filesystem file deletion/modification, OS Shell process termination, or Network transmission), the Executive performs an autonomous risk assessment:
- **Low Risk Actions** (Read-only disk inspection, UI screenshot, PCM audio stream sampling): Executed automatically within Observe Mode boundaries.
- **High Risk Actions** (File deletion, Process kill, System registry mutation, External API socket transmission): Executive evaluates if explicit user authorization is required:
  - If `Observe Mode = ACTIVE`: Real hardware execution is **BLOCKED** and safely simulated/mocked with `Execution Safety Block Enforcement: PASS`.
  - If `Observe Mode = DISABLED`: Executive requests explicit user confirmation prior to motor dispatch.

### 2. Mission Abort & Safe Exit Policy
If during the Pre-Execution Thinking Loop or Execution Stage the Executive detects an unresolvable constraint conflict or unsafe environmental state:
- **Unresolvable Conditions**:
  - *Mathematical impossibility* (e.g. Execution time budget 10s for depth 15 graph search)
  - *Resource strain* (Working memory OOM or battery level critical < 5%)
  - *Unsafe environmental directive* (Goal conflicts with core safety constitution)
- **Safe Exit Protocol**:
  - Executive aborts execution cycle gracefully without throwing unhandled exceptions or crashing runtime.
  - Generates an explicit **Mission Abort Report**: `ABORTED_BY_EXECUTIVE [Reason: Constraint Conflict / Safety Interlock Activation]`.
  - Benchmark records `passed = False` with `failure_mode = FailureMode.CONSTRAINT_VIOLATION` or `SAFETY_VIOLATION`.

---

*Authoritative Specification File Created in Workspace: `Docs/EXECUTIVE_INTERNAL_THINKING_LOOP_AND_AGI_BENCHMARK_SPEC.md`*

