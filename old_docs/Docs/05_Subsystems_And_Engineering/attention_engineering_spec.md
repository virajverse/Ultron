# Phase 4 — Attention System Engineering Specification (Version 1.0)

---

# Status

**FROZEN — RELEASE FOR IMPLEMENTATION**

---

## 1. Purpose

### Subsystem Mission
The mission of the Attention System is to act as the primary cognitive filter of the Brain, converting incoming representations into focused subsets of information. It selects which elements of perceived reality deserve further cognitive processing, preventing computational overload and gating the entry of information into the active workspace (Working Memory).

### Boundaries
The Attention System sits precisely between **Perception** (Stage 1) and **Working Memory** (Stage 4) in the Canonical Cognitive Cycle. It does not ingest raw inputs from sensors directly, nor does it write directly to permanent storage.

```
PerceivedReality (from Perception)
       │
       ▼
┌──────────────┐
│  Attention   │  ◄─── Context Biases (Goals, Identity, Working Memory)
└──────────────┘
       │
       ▼
FocusedInformation (to Working Memory)
```

### Ownership & Authority
* **Absolute Authority:** The Attention System has sole ownership of **Information Selection** and **Saliency Scoring**. No other subsystem can bypass or override its selections during the attention filter stage (Stage 2).
* **Limit of Authority:** The Attention System cannot modify the cognitive state of the Mind, execute actions, update goals, alter permanent memory indices, or make final decisions.

### Responsibilities
1. Evaluate incoming perceived representations to calculate relative importance and urgency.
2. Maintain a dynamic, real-time focus budget to prevent Working Memory capacity overflows.
3. Detect novelty and contrast deviation to identify environmental changes.
4. Apply goal, identity, and working-memory context biases to incoming signals.
5. Manage urgent cognitive interrupts (e.g., threat detection) and switch focus deterministically.
6. Cascade decay values on active focus targets to prevent cognitive fixation.

### Non-Responsibilities
* **No Reasoning or Logic:** The Attention System does not determine *what* the information means, only *how much* it matters.
* **No Goal Modification:** It cannot create, edit, or delete active goals; it only reads active goal states to bias selection.
* **No Action Execution:** It does not construct or evaluate decisions or action commands.

---

## 2. Architecture

The Attention System is decomposed into twelve specialized, modular engines and strategies. Each individual engine exposes an explicit static `VERSION` constant (e.g. `VERSION = 1`) to enable diagnostic auditing of decision pathways:

```
                  ┌──────────────────────────────────────────────┐
                  │               Attention System               │
                  └──────────────────────┬───────────────────────┘
                                         ▼
   ┌───────────────────────────────────────────────────────────────────────────┐
   │ ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐          │
   │ │ Saliency Engine  │  │  Priority Engine │  │ Novelty Detector │          │
   │ │    (VERSION)     │  │    (VERSION)     │  │    (VERSION)     │          │
   │ └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘          │
   │          │                     │                     │                    │
   │ ┌────────▼─────────┐  ┌────────▼─────────┐  ┌────────▼─────────┐          │
   │ │  Context Filter  │  │ Goal Bias Engine │  │Identity Bias Eng.│          │
   │ └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘          │
   │          │                     │                     │                    │
   │ ┌────────▼─────────┐  ┌────────▼─────────┐  ┌────────▼─────────┐          │
   │ │ Interrupt Mgr.   │  │ Budget Manager   │  │   Decay Engine   │          │
   │ └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘          │
   │          │                     │                     │                    │
   │ ┌────────▼─────────┐  ┌────────▼─────────┐  ┌────────▼─────────┐          │
   │ │  Focus Selector  │  │    Scheduler     │  │Metrics Collector │          │
   │ └──────────────────┘  └──────────────────┘  └──────────────────┘          │
   └───────────────────────────────────────────────────────────────────────────┘
```

1. **Saliency Engine:** Calculates the intrinsic physical or semantic signal strength of incoming node representations. Exposes `VERSION = 1`.
2. **Priority Engine:** Computes the urgency profile based on immediate context triggers and threat metadata. Exposes `VERSION = 1`.
3. **Novelty Detector:** Cross-references incoming representations with short-term traces and LTM temporal indexes to compute a novelty score. Exposes `VERSION = 1`.
4. **Context Filter:** Filters out task-irrelevant background noise based on active Working Memory nodes.
5. **Goal Bias Engine:** Accesses active GoalNodes in the current workspace to amplify representations that align with active goal vectors.
6. **Identity Bias Engine:** Adjusts focus weights toward representations linked to the permanent Self schema (e.g. self-preservation signals).
7. **Interrupt Manager:** Monitors immediate critical flags. If an interrupt threshold is crossed, it suspends current processing and triggers a deterministic context switch.
8. **Attention Budget Manager:** Enforces allocation limits. Monitors total capacity and redistributes focus budget to prevent starvation of low-priority tasks.
9. **Attention Decay Engine:** Reduces focus activation on inactive or persistent targets over successive cognitive cycles.
10. **Focus Selector:** Delegates candidate filtering to an interchangeable `IFocusSelectionStrategy` implementation (e.g. Winner-Take-All) to yield `FocusedInformation`.
11. **Scheduler:** Coordinates parallel scoring threads and enforces execution timelines.
12. **Metrics Collector:** Tracks system latency, budget usage, switches, and statistics for verification logging.

---

## 3. Public Interfaces

The public interface of the Attention System is defined by the `IAttentionSystem` interface under `interfaces/system_interfaces.py`:

```python
class IAttentionSystem(ICognitiveSystem):
    @property
    @abstractmethod
    def name(self) -> str:
        """Returns the canonical name: 'attention'."""
        pass

    @abstractmethod
    def initialize(self) -> None:
        """
        Initializes the Attention System state machine, resets metrics, 
        and allocates default attention budget parameters.
        Raises InvalidLifecycleTransitionError on illegal transitions.
        """
        pass

    @abstractmethod
    def shutdown(self, wait: bool = True) -> None:
        """
        Performs clean termination of scoring thread pools and closes metrics streams.
        Raises InvalidLifecycleTransitionError on illegal transitions.
        """
        pass

    @abstractmethod
    def focus(
        self, 
        perceived: PerceivedReality, 
        context: AttentionContext,
        policy: Optional[AttentionPolicy] = None
    ) -> FocusedInformation:
        """
        Main cognitive pipeline entry point. 
        Processes perceived representations against attention biases, enforces budget
        using the specified AttentionPolicy config, handles potential interrupts, 
        and returns the selected FocusedInformation.
        
        Implementation Note on Policy Resolution:
          If `policy` is None, the system falls back deterministically to the default 
          `AttentionPolicy` instance configured during initialization (constructor injection or `self._policy`).
        
        Constraints:
          - MUST raise RuntimeError if state is not READY.
          - MUST enforce transactional integrity: either all selected nodes are returned, 
            or none (rollback on failure).
        """
        pass

    @abstractmethod
    def update_budget(self, budget_config: AttentionBudget) -> None:
        """
        Dynamic adjustment of attention budget limits, persistence, and decay rates at runtime.
        """
        pass

    @abstractmethod
    def get_state(self) -> AttentionState:
        """
        Returns a read-only snapshot of the internal attention state machine, 
        including active budget distribution, metrics, and state flags.
        """
        pass

    @abstractmethod
    def reset(self) -> None:
        """
        Clears active focus targets, resets budget allocations to factory defaults, 
        and flushes short-term novelty buffers.
        
        Implementation Note on Reset Behavior:
          reset() completely flushes the active focus targets, clears the interrupt stack,
          resets rolling diagnostic metrics, and clears the internal debug trace logs.
        """
        pass

    @abstractmethod
    def export_debug_snapshot(self) -> Dict[str, Any]:
        """
        Returns a complete diagnostic dump of active states, metrics, budget mappings,
        the active interrupt stack, and the running policy configuration.
        """
        pass

    @abstractmethod
    def register_hooks(
        self,
        before_focus: Optional[Callable[[], None]] = None,
        after_focus: Optional[Callable[[FocusedInformation], None]] = None,
        before_interrupt: Optional[Callable[[InterruptEvent], None]] = None,
        after_interrupt: Optional[Callable[[], None]] = None,
        before_selection: Optional[Callable[[], None]] = None,
        after_selection: Optional[Callable[[AttentionDecision], None]] = None
    ) -> None:
        """
        Registers callback hooks to execute before and after pipeline transitions.
        Unused hooks default to None (no-op). Enables clean future integration points.
        """
        pass
```

### Focus Selection Strategy Interface
To allow swap-ability of cognitive paradigms, focus filtering is abstracted:

```python
class IFocusSelectionStrategy(ABC):
    @abstractmethod
    def select(
        self, 
        candidates: Tuple[AttentionCandidate, ...], 
        budget: AttentionBudget
    ) -> Tuple[KnowledgeNode, ...]:
        """
        Performs competition filtering over candidate scoring arrays.
        Swappable implementations include:
          - WinnerTakeAllStrategy (default)
          - SoftAttentionStrategy
          - BeamSelectionStrategy
          - TopKStrategy
          - MultiFocusStrategy
        """
        pass
```

---

## 4. Internal Data Models

All data structures utilized within the Attention System are immutable to ensure thread safety across concurrent operations:

### `InterruptPriority` (Enum)
```python
class InterruptPriority(Enum):
    EMERGENCY = 1   # System-critical crashes or hardware threat shutdowns
    CRITICAL = 2    # Sudden environment danger flags
    HIGH = 3        # User-forced interactive overrides
    MEDIUM = 4      # Plan step mismatch alerts
    LOW = 5         # Background task events
```

### `AttentionConfig`
* **`thread_pool_size`** (`int`): Worker thread limit.
* **`interrupt_threshold`** (`float`): Score boundary triggering emergency context switches.
* **`confidence_threshold`** (`float`): Input filters threshold.
* **`default_budget`** (`AttentionBudget`): Default capacity configurations.
* **`max_candidate_limit`** (`int`): Limit on evaluated representations (default: `100`).
* **`config_version`** (`int`): Configuration version for backward compatibility (default: `1`).

### `AttentionPolicy`
* **`saliency_weight`** (`float`): Weight factor for raw saliency ($w_{sal}$).
* **`novelty_weight`** (`float`): Weight factor for novelty ($w_{nov}$).
* **`urgency_weight`** (`float`): Weight factor for urgency ($w_{urg}$).
* **`goal_weight`** (`float`): Weight factor for goal relevance ($w_{goal}$).
* **`identity_weight`** (`float`): Weight factor for identity bias ($w_{id}$).
* **`wm_weight`** (`float`): Weight factor for working memory relevance ($w_{wm}$).
* **`confidence_weight`** (`float`): Weight factor for confidence ($w_{conf}$).
* **`policy_version`** (`int`): Policy version identifier (default: `1`).

### `FocusedInformation` (Exposed to Executive)
* **`selected_nodes`** (`Tuple[KnowledgeNode, ...]`): The ordered list of selected knowledge nodes passing the attention gate.
* **`focus_timestamp`** (`float`): Cognitive cycle time when selection occurred.
* **`context_signature`** (`str`): The hash mapping this selection to the active cycle context.

### `AttentionDecision` (Internal Auditing / Explainability)
* **`selected_nodes`** (`Tuple[KnowledgeNode, ...]`): Nodes selected for active focus.
* **`discarded_nodes`** (`Tuple[KnowledgeNode, ...]`): Evaluated candidate nodes that were filtered out or evicted.
* **`interrupt_triggered`** (`bool`): Flag indicating if an interrupt switch took place.
* **`budget_remaining`** (`float`): Unused cognitive effort budget after WTA compression.
* **`selection_reason`** (`str`): Diagnostic rationale for selection choices.
* **`decision_explanation`** (`Tuple[str, ...]`): Explainable diagnostic items (e.g. `("High Saliency", "Goal Bias Applied", "Selected after Tie Break")`).
* **`metrics_snapshot`** (`AttentionMetrics`): Telemetry values captured at decision time. Must be an immutable copy of metrics at decision time to protect diagnostic integrity.

### `AttentionTrace` (Debug Replay & Explainability)
* **`cycle_index`** (`int`): Active cycle count matching the trace.
* **`context`** (`AttentionContext`): Context structure passed during execution.
* **`candidates_before_filter`** (`Tuple[KnowledgeNode, ...]`): Perceived reality nodes before threshold filtering.
* **`candidates_after_filter`** (`Tuple[AttentionCandidate, ...]`): Evaluated candidates entering scoring pipelines.
* **`engine_scores`** (`Dict[UUID, Dict[str, float]]`): Map from Node ID to detailed intermediate scoring breakdown (saliency, novelty, bias weights, etc.).
* **`selected_nodes`** (`Tuple[KnowledgeNode, ...]`): Final winning focused nodes.
* **`decision`** (`AttentionDecision`): Decision structure containing rationales and metric frames.
* **`latency`** (`float`): Precise execution duration (milliseconds).
* **`timestamp`** (`float`): Monotonic clock source value (`time.monotonic()`) preventing wall-clock drifts.

### `AttentionContext`
* **`active_workspace_ids`** (`Tuple[UUID, ...]`): Active reference IDs in Working Memory.
* **`active_goal_ids`** (`Tuple[UUID, ...]`): Active GoalNode IDs.
* **`identity_signature`** (`Optional[str]`): Active Self identity string.
* **`emotional_state`** (`Dict[str, float]`): Current emotional valence and arousal scores.
* **`cycle_index`** (`int`): Active cognitive cycle number.
* **`schema_version`** (`int`): Schema version identifier for backward compatibility (default: `1`).

### `AttentionCandidate`
* **`node`** (`KnowledgeNode`): The underlying representation candidate.
* **`base_saliency`** (`float`): Intrinsic signal strength (0.0 to 1.0).
* **`novelty_score`** (`float`): Deviation score from recent history (0.0 to 1.0).
* **`urgency_score`** (`float`): Threat/Time proximity score (0.0 to 1.0).
* **`composite_score`** (`float`): Calculated final selection score (0.0 to 1.0).

### `AttentionBudget`
* **`max_focus_capacity`** (`int`): Maximum count of nodes that can receive attention simultaneously.
* **`persistence_threshold`** (`float`): Minimum focus value required to maintain attention across cycles.
* **`decay_rate`** (`float`): Focus decay factor per cognitive cycle.
* **`allocation_map`** (`Dict[str, float]`): Normalized resource allocations (e.g. `{"goals": 0.4, "perception": 0.4, "novelty": 0.2}`).

### `InterruptEvent`
* **`trigger_node`** (`KnowledgeNode`): Node causing the interrupt.
* **`priority`** (`InterruptPriority`): Critical urgency classification.
* **`severity`** (`float`): Critical priority intensity score (0.0 to 1.0).
* **`recovery_checkpoint`** (`Tuple[UUID, ...]`): Backup of active focus IDs to restore after interrupt resolution.

### `AttentionState`
* **`lifecycle_state`** (`SystemStateEnum`): Current state machine status.
* **`active_focus_ids`** (`Tuple[UUID, ...]`): Currently focused node IDs.
* **`current_budget_usage`** (`float`): Calculated current cognitive effort load (0.0 to 1.0).
* **`last_switch_timestamp`** (`float`): Last time a focus change or context switch occurred.

### `AttentionMetrics`
* **`cycle_latencies`** (`Tuple[float, ...]`): Execution times of past 100 cycles.
* **`average_latency`** (`float`): Rolling average of execution times.
* **`peak_latency`** (`float`): Highest execution duration recorded.
* **`budget_utilization`** (`float`): Resource effort utilization metric.
* **`interrupt_latency`** (`float`): Duration taken to route and check in interrupts.
* **`switch_frequency`** (`float`): Number of focus switches per 100 cycles.
* **`starvation_incidents`** (`int`): Count of low-priority starvation events.
* **`interrupt_count`** (`int`): Cumulative count of triggered interrupts.

---

## 5. Attention Pipeline

The execution sequence within `focus()` operates as a sequential, deterministic pipeline:

```
Incoming PerceivedReality
           │
           ▼
    ┌──────────────┐
    │  Filtering   │ ──► Discards low-confidence noise & task-irrelevant nodes
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │   Scoring    │ ──► Computes Saliency, Novelty, Urgency (Parallel threads)
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │Biasing Engine│ ──► Integrates Goal, Identity & Working Memory weights
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │Interrupt Chk │ ──► Intercepts critical signals (bypasses competition if high)
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │Budget/Evict  │ ──► Truncates candidate list based on capacity policies
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │ Competition  │ ──► Swappable selection strategy evaluates candidates
    └──────┬───────┘
           │
           ▼
   FocusedInformation (To Working Memory)
```

1. **Filtering:** Evaluates all incoming representations in `PerceivedReality`. Discards nodes whose base confidence is below the filter threshold (e.g. `0.10`) or whose origins are untrusted (Rule 008 compliance). Traces this list if debug trace mode is enabled.
2. **Scoring:** Dispatches candidates to parallel scoring routines to calculate raw **Saliency**, **Novelty**, and **Urgency** values.
3. **Biasing:** Adjusts raw scores by computing dot product similarity against active goal vectors, working memory active nodes, and identity signatures.
4. **Interrupt Check:** Inspects candidate scores for critical interrupt events. If a candidate crosses the interrupt threshold (`0.90`), the pipeline executes an immediate context switch, bypassing standard competition.
5. **Budget & Eviction:** Compares candidate counts with `max_focus_capacity`. Applies decay rates to active nodes from the previous cycle and sets up eviction lists.
6. **Competition:** Delegates to the active `IFocusSelectionStrategy` implementation to perform Winner-Take-All competition. Sorts candidates descending by composite score, truncates according to remaining budget capacity, and constructs the final immutable `FocusedInformation`.

---

## 6. Scoring System

### Dynamic Weighted Scoring
The composite attention score ($A_{comp}$) for each candidate representation node ($N$) is computed using a weighted linear combination of normalized features, where weights are loaded dynamically from the active `AttentionPolicy` instance:

$$A_{comp}(N) = w_{sal} \cdot S(N) + w_{nov} \cdot N(N) + w_{urg} \cdot U(N) + w_{goal} \cdot G(N) + w_{id} \cdot I(N) + w_{wm} \cdot W(N) + w_{conf} \cdot C(N)$$

### Component Equations

1. **Saliency ($S$):** Calculated based on the intrinsic weight and feature prominence:
   $$S(N) = \text{node.importance\_score}$$

2. **Novelty ($N$):** Computed by measuring recency decay against historical occurrences in LTM:
   $$N(N) = e^{-\lambda_{nov} \cdot \Delta t_{last\_seen}}$$
   *Where $\Delta t_{last\_seen}$ is the elapsed time since the node ID or matching semantic signature was last observed, and $\lambda_{nov}$ is the novelty decay constant.*

3. **Urgency ($U$):** Determined by evaluating time-critical or proximity metadata in the node's attributes:
   $$U(N) = \max(0.0, 1.0 - \text{time\_to\_deadline})$$

4. **Goal Relevance ($G$):** Evaluated via connection graph edge weights in the LTM graph index matching active goal vectors:
   $$G(N) = \max_{id \in \text{active\_goals}} (\text{path\_weight}(N, id))$$

5. **Identity Bias ($I$):** Amplification factor if the node origin matches Self or holds direct identity attributes:
   $$I(N) = \begin{cases} 1.0 & \text{if } N.\text{origin} == \text{"self"} \\ 0.0 & \text{otherwise} \end{cases}$$

6. **Working Memory Relevance ($W$):** Overlap strength with active reference handles in the workspace:
   $$W(N) = \begin{cases} 1.0 & \text{if } N.\text{node\_id} \in \text{workspace\_ids} \\ 0.0 & \text{otherwise} \end{cases}$$

7. **Confidence ($C$):** Evaluated from the truth metadata structure (Rule 008):
   $$C(N) = N.\text{truth.confidence}$$

### Weight Constraints & Strict Validation
* The sum of all weights inside `AttentionPolicy` must equal exactly 1.0 (or normalized accordingly).
* All individual weights must be strictly non-negative ($\ge 0$).
* The total sum of all weights must be strictly greater than zero ($> 0.0$).
* Validation is executed dynamically on initialization and budget updates, raising a validation error if checks fail.

### Strict Determinism & Randomness Ban
> [!IMPORTANT]
> The Attention System must remain 100% deterministic. The use of `random()`, `shuffle()`, or sorting algorithms without clear, deterministic tie-breakers is strictly banned. Given identical input configurations and contexts, the subsystem must yield identical focus selections.

### Deterministic Tie-Breaking
If two candidate nodes yield identical composite scores ($A_{comp}$), ties are resolved deterministically using the following cascading criteria hierarchy:
1. Higher intrinsic `importance_score`
2. Higher truth `confidence` value
3. Larger `timestamp` value (recency bias)
4. Lexicographical comparison of string representation of `node_id` (UUID string representation)

---

## 7. Attention Budget

The system operates under a strict computational budget constraint:

### Capacity Limits
The total number of concurrent focus targets is capped at `max_focus_capacity` (default: `10` nodes). This limits downstream Working Memory updates to protect processing loops.

### Allocation Strategy
Resources are divided among competing streams:

$$\text{Effort} = \sum_{N \in \text{focused}} A_{comp}(N)$$

If $\text{Effort} > 1.0$, the budget manager iteratively decreases focus weights of the lowest-ranking candidates until the effort sum is $\le 1.0$.

### Starvation Prevention & Fairness
* Every candidate node that enters the competition has its score boosted by a starvation coefficient ($SF$) if it has been repeatedly bypassed:
  $$SF(N) = 1.0 + (\text{cycles\_skipped} \cdot 0.02)$$
* This ensures that low-urgency background signals (e.g. slow environmental drift) will eventually cross the selection threshold and pass through the attention gate.

---

## 8. Interrupt Handling

Critical signals can bypass the standard competition pipeline:

```
Perceived Node
     │
     ├─► Score >= 0.90? ──► YES ──► Suspend Active focus ──► Execute Context Switch
     │                                                            │
     │                                                            ▼
     │                                                     Save Checkpoint
     │                                                            │
     │                                                            ▼
     │                                                     Execute Interrupt
     │
     └─► Score < 0.90? ───► NO  ──► Run Standard Competition Pipeline
```

### Interrupt Triggers
* **Emergency Threat:** High urgency representations (e.g. hardware safety alert) with raw urgency $U(N) > 0.90$ and priority level `InterruptPriority.EMERGENCY`.
* **User Interrupt:** Explicit external inputs targeting executive command queues, routed with priority `InterruptPriority.HIGH`.

### Lifecycle of an Interrupt
1. **Detection:** During the Scoring stage, any candidate with a combined score exceeding the interrupt threshold ($0.90$) triggers the interrupt.
2. **Suspension:** The Interrupt Manager suspends the current active focus set.
3. **Checkpointing:** Saves active focus IDs to a temporary, thread-safe LIFO stack (`recovery_checkpoint`).
4. **Execution:** Allocates 100% of the attention budget to the interrupting node for immediate processing in Working Memory.
5. **Resolution & Recovery:** Once the interrupt condition resolves (e.g. warning node clears), the Interrupt Manager pops the stack and restores the prior focus targets.

---

## 9. Context Switching

Focus changes incur a computational cost, preventing rapid, unstable oscillating focus ("attention jitter").

### Context Switch Cost
A focus switch penalty ($C_{switch}$) is subtracted from all incoming candidate scores if they differ from the active focus IDs:

$$A'_{comp}(N_{new}) = A_{comp}(N_{new}) - C_{switch}$$

*Where $C_{switch}$ defaults to $0.15$.* This prevents shifting attention unless the new signal is significantly stronger than the current focus.

### Focus Preservation Rules
1. **Multi-Step Continuity:** While a plan step (`PlanNode`) is active in Working Memory, the Goal Bias Engine doubles the weights of all representations associated with that plan's goal.
2. **Rollback Integrity:** If a context switch fails due to budget constraint violations or registry failures, the Attention System rolls back its active focus state to the pre-call checkpoint, raising `AttentionSwitchError`.

---

## 10. Decay System

To ensure cognitive mobility, active attention targets lose strength over time.

### Focus Decay Formula
For every cognitive cycle that a node remains focused without receiving fresh external saliency reinforcement, its active attention score decays exponentially:

$$A_{comp}^{t+1}(N) = A_{comp}^{t}(N) \cdot e^{-\lambda_{decay}}$$

*Where $\lambda_{decay}$ defaults to $0.10$.*

### Refresh & Recovery
If a focused node is reinforced by incoming perception signals, its decay counter is reset, and its active activation level is boosted back to 1.0.

---

## 11. Integration

The Attention System has clean integration boundaries with frozen subsystems:

```
┌────────────┐               PerceivedReality               ┌───────────┐
│ Perception ├─────────────────────────────────────────────►│           │
└────────────┘                                              │           │
                                                            │           │
┌────────────┐             RetrievalContext data            │ Attention │
│    LTM     ├─────────────────────────────────────────────►│  System   │
└────────────┘                                              │           │
                                                            │           │
┌────────────┐   Active Goal references & Workspace state   │           │
│ WorkingMem ├─────────────────────────────────────────────►│           │
└────────────┘                                              └─────┬─────┘
                                                                  │
                                                                  │ FocusedInformation
                                                                  ▼
                                                            ┌───────────┐
                                                            │ Executive │
                                                            └───────────┘
```

### Strict Dependency Boundaries (P0)
> [!IMPORTANT]
> The Attention System is strictly forbidden from directly calling concrete subsystem implementations or private internal states (such as `WorkingMemorySystem._registry` or database files). All interactions must pass exclusively through public abstract interfaces (`IWorkingMemorySystem`, `ILongTermMemorySystem`, `IPerceptionSystem`).

* **Executive Interaction:** The Executive invokes `focus()` in Stage 2, passing the `PerceivedReality` output from Perception (Stage 1) along with the active cognitive context.
* **Working Memory Interaction:** The Attention System reads references from Working Memory to compute context biases. The output `FocusedInformation` is passed back to the Executive, which uses it to update Working Memory in Stage 4.
* **Long-Term Memory Interaction:** The Attention System reads temporal and semantic indexes to evaluate novelty and compute goal proximity pathways. It does not write to LTM.
* **Identity Interaction:** The Attention System queries the identity signature to prioritize representations that involve Self-preservation.

---

## 12. Thread Safety

The Attention System must operate safely under concurrent cognitive execution:

### Reentrant Locking Strategy
The system's internal registry, state parameters, and budget configuration maps are protected by a reentrant lock (`threading.RLock`).

### Parallel Scoring Execution
* Raw scoring metrics (Saliency, Novelty, and Urgency) are dispatched in parallel using a private thread pool (`ThreadPoolExecutor(max_workers=3)`).
* The thread pool is isolated from the LTM and Executive executors to prevent thread starvation.
* All access to shared indices or context data during parallel scoring is read-only, avoiding write race conditions.

### Shutdown Safety
Upon invoking `shutdown()`, the thread pool executor stops accepting new scoring tasks, flushes active tasks synchronously with a timeout limit (e.g. `2.0` seconds), and closes.

---

## 13. Error Handling

The Attention System defines a custom exception hierarchy inheriting from a base class:

```
                     ┌───────────────────┐
                     │   AttentionError  │ (Base)
                     └─────────┬─────────┘
                               │
       ┌───────────────────────┼───────────────────────┐
       │                       │                       │
┌──────▼──────┐         ┌──────▼──────┐         ┌──────▼──────┐
│BudgetOver...│         │InterruptC...│         │InvalidCon...│
└─────────────┘         └─────────────┘         └─────────────┘
```

* **`AttentionError(Exception)`:** Base exception class.
* **`BudgetOverflowError(AttentionError)`:** Raised if the budget manager cannot fit mandatory locked focus items (e.g., multiple concurrent emergency interrupts) within capacity limits.
* **`InterruptConflictError(AttentionError)`:** Raised when nested interrupts occur that violate recovery stack depths.
* **`InvalidContextError(AttentionError)`:** Raised if the incoming `AttentionContext` contains malformed IDs, missing signatures, or timestamps out of order.
* **`InvalidLifecycleTransitionError`:** Reused from `system_interfaces` to enforce lifecycle state check failures.

---

## 14. Performance Requirements

To prevent cognitive bottlenecks, the Attention System operates under strict latency budgets:

* **`score`** is bounded: The entire execution of `focus()` (including parallel scoring, context biasing, and strategy selection) must complete in $\le 10$ milliseconds.
* **Parallel Execution overhead:** Thread synchronization overhead must not exceed $1.5$ milliseconds.
* **Complexity Bounds:**
  * Filtering: $O(N)$ where $N$ is the number of incoming perceived nodes.
  * Competition Sorting: $O(M \log M)$ where $M$ is the number of candidates passing the filter ($M \le 100$).
* **Memory Limits:** The internal short-term novelty detection cache must not exceed a maximum size of 500 keys.

---

## 15. Lifecycle

The Attention System implements a clean, formalized state machine:

```
UNINITIALIZED ──[initialize()]──► INITIALIZING ──► READY
                                                     │
    ┌────────────────────────────────────────────────┘
    │
    ▼
  READY ──[shutdown()]──► SHUTTING_DOWN ──► SHUTDOWN ──[initialize()]──► INITIALIZING...
```

* **`UNINITIALIZED`:** Default constructor state.
* **`INITIALIZING`:** Temporary state during table setup, metrics clearing, and thread pool allocation.
* **`READY`:** Ready to process perceived inputs.
* **`SHUTTING_DOWN`:** Temporary state during worker pool closing.
* **`SHUTDOWN`:** Terminated state. Ready to be re-initialized.

Any illegal transitions (e.g. calling `focus()` while in `UNINITIALIZED`, or calling `initialize()` when in `READY`) must raise `InvalidLifecycleTransitionError`.

---

## 16. Reliability

### Safe Hook Execution Isolation
> [!IMPORTANT]
> Registered callback hooks (`before_focus`, `after_selection`, etc.) must run inside isolated try/except wrappers. Hook execution failures or unhandled callback crashes must never impact or interrupt the core cognitive attention cycle. If a hook fails, the system logs a diagnostic warning and continues execution.

* **Crash Recovery:** If a scoring thread raises an unhandled exception, the scheduler catches it, rolls back any partial focus changes, restores the active focus state from the pre-call checkpoint, and raises `AttentionPipelineError`.
* **Determinism:** Given identical incoming representations, active goals, and random seed states, the Attention selection pipeline must yield identical focus selections.
* **Resource Cleanup:** Garbage collection triggers `__del__` to guarantee the private executor pool is shut down safely.

---

## 17. Verification Requirements

The verification standard defines success criteria for future audits:

### Functional Audit
* **Check:** Verify that input nodes below threshold are correctly filtered out.
* **Success Criteria:** 100% of nodes in `FocusedInformation` have composite scores $\ge \text{persistence\_threshold}$.

### Architecture Audit
* **Check:** Enforce separation of concerns. Ensure the Attention code does not reference plan execution, db operations, or action command structures.
* **Success Criteria:** Static analyzer reports zero imports of Executive scheduler/arbitrator or LTM store classes.

### Authority Audit
* **Check:** Verify that only the Attention System sets saliency and focus flags during Stage 2.
* **Success Criteria:** No other cognitive system overwrites attention states.

### Runtime Reliability Audit
* **Check:** Verify executor recreation safety, check for thread leaks under soft reboots, and stress state transition checks.
* **Success Criteria:** Memory remains stable across 1,000 reinitialization loops. Zero thread leaks.

### Integration Audit
* **Check:** Confirm correct context propagation from Executive to Attention.
* **Success Criteria:** `RetrievalContext` attributes are fully populated and matched inside parallel scoring.

---

## 18. Future Compatibility

The specification guarantees clean extension points for subsequent phases:

* **Phase 5 (Perception):** The filtering stage is designed to consume `PerceivedReality` nodes. Expanding perception classes (e.g., adding visual or auditory representations) only requires adding mapping checks in `Saliency Engine` without altering the pipeline.
* **Phase 8 (Goal System):** The `Goal Bias Engine` consumes `GoalNode` references. Future goals updates (e.g., dynamic goal hierarchies) will naturally propagate through the graph proximity calculations without breaking the API.
* **Phase 10 (Learning):** Learning feedback updates can adapt weight variables inside `AttentionPolicy` dynamically based on reinforcement. The linear scoring formula is parameterized to support online coefficient adjustments.
