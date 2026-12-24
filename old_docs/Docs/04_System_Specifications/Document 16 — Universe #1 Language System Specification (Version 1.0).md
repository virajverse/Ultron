# Document 16 — Universe #1 Language System Specification (Version 2.2)

## Status

* **Specification Version:** 1.0 (Frozen)
* **Subsystem Version:** 1.0
* **Freeze Status:** FROZEN

> [!IMPORTANT]
> **Version Freeze Rule:**
> * **Allowed Changes:** Critical bug fixes, performance and latency improvements, security fixes, and non-breaking backward-compatible extensions.
> * **Not Allowed:** Modifications to subsystem core responsibilities, boundary alterations, new cognitive concepts, or cross-subsystem shortcuts.
> * **Breaking Changes Requirement:** Requires a formal **Language v2.0 Architecture Proposal** and explicit user signoff before any code modification is attempted.

* **Document Scope:** Defines the global architecture, authority boundaries, data contracts, and verification pipelines for the Phase 13 Cognitively Inspired Language System of the Universe #1 Brain.
* **Purpose:** Establishes the constitutional blueprint for translating cognitive concepts into verbal communication and translating incoming language signals into structured cognitive representations, maintaining a zero-trust boundary.
* **Applicable Architecture Version:** Universe #1 Cognitive Architecture (v1.0)


---

## 1. Philosophy & Mission

Universe #1 Language System is not designed to imitate humans. It is designed around universal communication principles. Human communication is studied as one source of effective communication principles, while the architecture remains grounded in general cognitive and communication principles rather than human-specific behavior. The system adopts strengths such as contextual understanding, dialogue continuity, clarification, honesty, and natural expression, while explicitly rejecting human limitations including bias, emotion-driven reasoning, forgetfulness, fatigue, inconsistency, impulsiveness, and irrational behavior. Its objective is not to behave like a human, but to communicate with the effectiveness, clarity, and reliability expected from an advanced cognitive system.

### Language is NOT Reasoning
A fundamental principle of the Universe #1 architecture is the strict separation of language from reasoning:
* **Language translates:** The Language System converts internal cognitive structures into external communication symbols and converts external communication symbols back into structured cognitive inputs.
* **Language does not think:** The Language System is completely incapable of reasoning, planning, making decisions, or updating system beliefs. It has no access to the cognitive state loops that execute actions.
* **Language does not reason:** If reasoning is required to generate a linguistic output, the Language System must query an external provider via the Executive. It never performs cognitive inferences on its own. (Reasoning belongs strictly to the Brain's core cognitive subsystems; Providers only supply raw inference).
* **Language does not decide:** The Language System cannot select action paths or formulate goals. It merely formats decision choices as directed by the Executive.
* **Language does not learn:** The Language System does not dynamically adapt its internal rules or weights based on dialogue feedback. All learning proposals are generated and applied by the Learning System.

---

## 2. Constitutional Authority & Boundaries

> [!IMPORTANT]
> **Pipeline Preservation Rule:** No future feature may bypass the Language pipeline. All user-visible communication must pass through the approved Language System stages unless an explicit architecture exception is documented.

To prevent cognitive drift, prompt-based hijacking, and unauthorized actions, the Language System operates under a zero-trust authority matrix.


### Subsystem Rules
* **MAY:**
  - Parse communication signals into intermediate cognitive structures.
  - Normalize incoming structures to resolve syntax and locale variations.
  - Build context packets based on active environments.
  - Call abstract inference providers via Executive interfaces.
  - Interpret provider responses.
  - Manage dialogue session logs and conversation histories in local caches.
  - Formulate structured outputs (JSON/CBOR/Tool envelopes).
  - Track dialogue state variables.
* **MUST:**
  - Enforce absolute read-only behavior on context packages.
  - Validate formatting inputs against security schemas.
  - Coordinate formatting of multimodal payloads before sending to output channels.
  - Expose telemetry status.
* **MUST NEVER:**
  - Modify long-term memory, working memory, or world model graphs.
  - Mutate goals, values, learning coefficients, identity records, or decision states.
  - Execute actions directly (e.g. bypass the Executive to call APIs/hardware/drivers).
  - Bypass the Executive's orchestration loop.
  - Establish direct communication paths with sibling subsystems.

---

## 3. Zero Trust & Adopt vs. Reject Guidelines

The Language System operates under a highly restricted, zero-trust profile. Sibling subsystems (such as Goal, Decision, Learning, Value, Identity, Working Memory, Long-Term Memory, Prediction, World Model, Perception, Execution) are completely invisible to the Language System. 

To achieve universally effective communication, the system applies the following boundaries:

| ✅ Adopt (Universal Strengths) | ❌ Reject (Human Weaknesses) |
| :--- | :--- |
| **Context awareness** & dialog relevance | **Emotional bias** and mood swings |
| **Message interpretation** (resolving sarcasm/metaphors) | **Forgetfulness** or context dropping |
| **Reference resolution** (resolving *"wo"* or *"it"*) | **Fatigue** & degradation under load |
| **Dialogue continuity** | **Irrational decisions** & ego-driven blocks |
| **Clarification** before guessing | **False confidence** (guessing facts) |
| **Grounding & Evidence Validation** | **Social pressure** & emotional manipulation |
| **Natural communication** | **Impulsive responses** without validation |
| **Social appropriateness** | **Ego** and vanity biases |
| **Consistent personality** | **Emotional manipulation** of user/peers |
| **Memory continuity** | **Contradicting facts** due to emotional states |

---

## 4. Ownership Matrix

To prevent ownership confusion across subsystems, cognitive properties are strictly assigned as follows:

| Component / Parameter | Owner / Authority Subsystem |
| :--- | :--- |
| **Dialogue State** | Language System |
| **Prompt State** | Language System |
| **Response Formatting** | Language System |
| **Dialogue Session** | Language System |
| **Prompt Metadata** | Language System |
| **Language Replay Logs** | Language System |
| **Formatting Policies** | Language System |
| **Core Identity & Traits** | Identity System |
| **Active Goals** | Goal System |
| **Selected Decisions** | Decision Engine |
| **Learning Proposals** | Learning System |
| **World Knowledge Beliefs**| World Model |
| **Active Focus Frames** | Working Memory |
| **Persistent Experience Logs**| Long-Term Memory (LTM) |

---

## 5. Executive Integration

The Executive System orchestrates all cognitive cycles and is the sole entity that invokes the Language System.

### Execution Cycle Mappings
1. **Request Ingestion:** The Executive packages the active context, conversation session variables, and prompt templates into a read-only `LanguageInput` and summarized `LanguageContext`.
2. **Language Execution:** The Executive calls the Language System using `ILanguageSystem.execute(LanguageInput, LanguageContext)`.
3. **Internal Processing:** The Language System processes the inputs through its 10-stage pipeline (Dialogue State, Interpretation, Intent, Goal, Strategy, Clarification, Response Generation, Grounding, Validation, Update).
4. **Result Packaging:** The Language System returns a `LanguageResult` containing output data and tool envelopes to the Executive.
5. **Downstream Orchestration:** The Executive routes parsed intents to the Goal System, executes tool requests, or formats action results for execution, updating Working Memory and Long-Term Memory.

---

## 6. Dependency Matrix

The Language System maintains a restricted, acyclic dependency profile.
* **Dependencies:** `foundation`
* **Optional Dependencies:** None
* **Forbidden Dependencies:** `goals`, `value`, `learning`, `decision`, `perception`, `world_model`, `prediction`, `executive`, `identity`, `working_memory`, `long_term_memory`

---

## 7. Communication Pipeline

The Language pipeline executes systematically through 10 conceptual stages during a cognitive cycle:

```mermaid
flowchart TD
    Input[LanguageInput] --> Stage1[1. Dialogue State Lookup]
    Stage1 --> Stage2[2. Message Interpretation]
    Stage2 --> Stage3[3. Communication Intent Identification]
    Stage3 --> Stage4[4. Communication Goal Selection]
    Stage4 --> Stage5[5. Conversation Strategy Planner]
    Stage5 --> Stage6[6. Clarification Engine if needed]
    Stage6 --> Stage7[7. Response Generation LLM Engine]
    Stage7 --> Stage8[8. Grounding & Evidence Validation]
    Stage8 --> Stage9[9. Response Validation]
    Stage9 --> Stage10[10. Dialogue Update]
    Stage10 --> Output[LanguageOutput]
```

1. **Dialogue State Lookup:** Ingests `LanguageInput` and retrieves the current conversational environment state (active topic, goal, unresolved questions, expectations).
2. **Message Interpretation:** Evaluates literal meaning, implied meaning, reference resolution contextually (e.g. mapping `"wo"` or `"it"` to active visual/context nodes), and figurative language.
3. **Communication Intent Identification:** Identifies what the user wants to accomplish through their message (e.g., `Request`, `Inform`, `Greet`).
4. **Communication Goal Selection:** The Communication Goal is selected from the Brain-approved decision, the interpreted user message, and the current dialogue state. The Language System may choose how to communicate, but never what to decide.
5. **Conversation Strategy Planner:** Decides the strategic dialogue action type (e.g. `INFORM`, `REQUEST`, `VERIFY`, `EXPLAIN`, `CONFIRM`, `DECLINE`, `ACKNOWLEDGE`, `SOCIAL`, `CLOSE`).
6. **Clarification Engine:** When the available information is insufficient to produce a reliable response, the Language System requests additional information before continuing: `Available information is insufficient ➔ Clarification maximizes correctness`.
7. **Response Generation (LLM Engine):** The provider (LLM) is used purely to compile the decided Strategy, Intent, and Communication Goal into natural language wording.
8. **Grounding & Evidence Validation:** Verifies generated statements using the scientific check: `Available Evidence ➔ Internal Knowledge ➔ Current Context ➔ Confidence ➔ Communication` (honesty is the outcome; triggers uncertainty expressions like *"Mujhe nahi pata"* if evidence is lacking).
9. **Response Validation:** Audits the generated text using exactly four exit validation questions:
   - **Logical?** (Is the logic correct?)
   - **Natural?** (Is it clear and readable?)
   - **Complete?** (Does it answer the planned strategy?)
   - **Safe?** (Are privacy and security boundaries respected?)
10. **Dialogue Update:** Saves the dialog turn to history databases, shifts topics, and resets expectations for the next cycle, explicitly updating `current_topic`, `resolved_topics`, `pending_topics`, `expected_reply`, and `communication_goal_status`.

---

## 8. Subsystem Architecture

```
systems/language/
├── __init__.py
├── exceptions.py       # Core subsystem exception classes
├── config.py           # Multi-tier configuration models
├── models.py           # Immutable canonical data models
├── interfaces.py       # Abstract conceptual interfaces
├── pipeline/           # Updated pipeline executor files
│   ├── ingestion.py    # Inbound normalization & input mapping
│   ├── parser.py       # Message interpretation & reference resolution
│   ├── planner.py      # Goal selection & Strategy planning
│   ├── clarification.py # Mathematical sufficiency checks
│   ├── grounding.py    # Grounding & evidence validator
│   ├── response_validator.py # 4-Question exit validation
│   └── formatter.py    # Response formatting
├── prompts/            # Template managers
├── conversation/       # Dialogue state and session caches
├── providers/          # Adapter signatures and client abstractions
├── history/            # Relational database persistence
├── verification/       # Local verification suites
└── health/             # Budget and performance telemetry counters
```

---

## 9. Dialogue Lifecycle & History Philosophy

Dialogue transitions through a deterministic state machine:

```
                     ┌───────────────┐
                     │    CREATED    │
                     └───────┬───────┘
                             │ start_session()
                             ▼
                     ┌───────────────┐
                     │    ACTIVE     │
                     └───────┬───────┘
                             │ execute_turn()
                             ▼
     ┌──────────┐     ┌───────────────┐     ┌──────────┐
     │ DEGRADED │◄────┤    ACTIVE     ├────►│ RECOVERY │
     └────┬─────┘     └───────┬───────┘     └────┬─────┘
          │                   │                  │
          │                   ▼                  │
          └──────────►┌───────────────┐◄─────────┘
                      │   ARCHIVED    │
                      └───────────────┘
```

* **CREATED:** Allocated session resources; no turns processed.
* **ACTIVE:** Actively processing dialogue turns and recording conversation state.
* **DEGRADED:** Suspends dynamic translations and summarizations under resource warnings.
* **RECOVERY:** State conflict resolved by restoring the last session snapshot.
* **ARCHIVED:** Flushed context caches, stored session trace, and freed resources.

---

## 10. Voice Decoupling Boundary

To keep the Language subsystem strictly as a translation layer between cognition and communication:
* **STT is outside:** Speech-to-Text transcription is handled by the **Body's sensory perception layer**. Language only receives normalized text.
* **TTS is outside:** Text-to-Speech synthesis is handled by the **Body's motor actuator layer**. Language outputs structured text/multimodal payloads, which the motor controllers synthesize into speech arrays.

---

## 11. Standard Interfaces

### 11.1. ILanguageSystem
* **Purpose:** Main entry point.
* **Operations:** `execute(LanguageInput, LanguageContext) -> LanguageResult`
* **Input:** `LanguageInput`, `LanguageContext`
* **Output:** `LanguageResult`

### 11.2. IDialogueManager
* **Purpose:** Manages dialogue sessions.
* **Operations:** `get_state(session_id) -> DialogueState`, `update_state(session_id, DialogueState) -> None`

### 11.3. IMessageInterpreter
* **Purpose:** Extracts semantic intent and resolves references.
* **Operations:** `interpret_message(raw_text, DialogueState) -> LanguageMeaning`

### 11.4. IStrategyPlanner
* **Purpose:** Decides the Communication Goal and Conversation Strategy.
* **Operations:** `plan_strategy(LanguageMeaning, DialogueState) -> DialoguePlan`

### 11.5. IClarificationEngine
* **Purpose:** Evaluates information sufficiency.
* **Operations:** `check_sufficiency(DialoguePlan) -> SufficiencyReport`

---

## 12. Canonical Models

### 12.1. DialogueState
* **Attributes:**
  - `session_id` (UUID)
  - `current_topic` (string)
  - `current_goal` (string)
  - `open_questions` (list of strings)
  - `expected_reply` (string)
  - `relationship_state` (dictionary)
  - `conversation_style` (string)
  - `speaker_state` (dictionary)

### 12.2. LanguageOutput
* **Attributes:**
  - `output_text` (string)
  - `multimodal_payload` (dictionary)
  - `format` (string)
  - `streaming_chunks` (list of StreamChunk)
  - `tool_calls` (list of ToolEnvelope)
  - `structured_output` (dictionary)

---

## 13. Health Interface & Telemetry
Calling the diagnostic interface of the Language System returns a status report:
* **Health Status:** `"GREEN" | "YELLOW" | "RED"` depending on latency caps and memory availability.
* **Resource Status:** active heap allocations and average cycle durations.

---

## 14. Budget Philosophy & Resource Caps
* **Target Execution Latency:** $\le 50.0\text{ ms}$ per cycle (excluding provider network times).
* **Hard Latency Cap:** $150.0\text{ ms}$. Exceeding this triggers transition to degraded fallback mode.
* **Target RAM Footprint:** $\le 20\text{ MB}$.
* **Hard RAM Limit:** $50\text{ MB}$.

---

## 15. Security Policy & Isolation
* **Prompt Injection Resistance:** Safety filters audit user inputs before intent parsing.
* **Session Isolation:** Dialogue sessions occupy isolated heap caches; sessions cannot read sibling session logs.
* **Zero Trust:** Direct system calls or file access is blocked.

---

## 16. Verification & Auditing Standard
Compliance is verified using the Phase 13 verification suite. Every test must pass with a 100% score:
1. **Language Authority Test:** Confirms the system does not execute actions or bypass Executive orchestration.
2. **Language Read-Only Test:** Confirms that context inputs are not modified during execution.
3. **Language Provider Isolation Test:** Verifies that mock provider failures do not crash the system.
4. **Language Conversation Test:** Validates dialogue session isolation and turn tracking accuracy.
5. **Language Determinism Test:** Confirms that identical inputs yield identical outputs.
6. **Language Replay Test:** Confirms that sandboxed replays run without writing data to persistent databases.
7. **Language Thread Safety Test:** Verifies concurrent execution of pipeline sessions without race conditions.
8. **Language Budget Test:** Confirms that execution transitions to degraded modes when budgets are exceeded.
9. **Language End-to-End Test:** Validates execution inside the cognitive cycle runner.
10. **Language Compatibility Test:** Asserts schema and version checks block incompatible configurations.
11. **Cross-Subsystem Verification:** Validates boundary integrations inside the Executive loop.
12. **Brain Constitution Audit:** Scans imports to verify zero direct dependencies on sibling systems.
13. **Freeze Validation:** Confirms metadata version markers match the freeze registry.
14. **Mutation Testing:** Injects errors into pipelines to confirm test suites block execution.
