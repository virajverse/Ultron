# Document 11 — Universe #1 Goal System Specification (Version 1.0)

---

# Status

**DRAFT V1.0 — RELEASE FOR REVIEW**

---

## 1. Purpose & Vision

### Subsystem Mission
The primary mission of the Goal System (Phase 8) is to manage the formation, structuring, scheduling, tracking, and arbitration of goals within the Universe #1 Brain. The Goal System is a purely cognitive formulation and valuation module. It does not execute decisions, select behaviors, or perform action control. It defines *what* states of the universe the agent intends to bring about and *why*, while delegating *how* and *when* to the Executive.

```
       ┌────────────────────────┐
       │   World Model (Truth)  │ (State of active reality)
       └───────────┬────────────┘
                   │
                   ▼ [WorldSnapshot]
       ┌────────────────────────┐
       │      Goal System       │ ◄─── Prediction Engine (Hypotheses)
       │  (Intent Formulation)  │
       └───────────┬────────────┘
                   │
                   ▼ [ActiveGoal / GoalSet]
       ┌────────────────────────┐
       │  Executive (Decision)  │ (Action selection & motor commands)
       └────────────────────────┘
```

### Vision
To provide the Universe #1 Brain with a structured hierarchy of intent, spanning long-term values to immediate task milestones. By maintaining a decoupled, priority-driven goal tree structure, the system allows the Executive to remain a lightweight, deterministic orchestrator. The Goal System enables the Brain to maintain focus across temporal gaps, evaluate environmental shifts against active objectives, and gracefully arbitrate resource conflicts under tight computational and physical constraints.

### Success Criteria
* **Low Latency:** Dynamic goal arbitration, prioritization, and scheduling must execute in under 5 ms for a tree containing up to 500 active goal nodes.
* **Hierarchical Integrity:** The goal representation must guarantee strict acyclicity (no child goal can be an ancestor of its parent) and support a single rooted hierarchy per execution context within a broader multi-session forest.
* **Stateless Isolation:** Goal evaluation cycles must read reality and predictions through immutable state snapshots, leaving the active World Model and external environments untouched.
* **Deterministic Behavior:** Given identical inputs (world snapshots, goals, prediction hypotheses, and resource budgets), the prioritizer and arbiter must yield identical priority rankings.
* **Crash-Free Integrity:** The system must degrade gracefully under memory or compute constraints without throwing uncaught exceptions or leaking threads.

### Failure Criteria
* **Authority Leakage:** The Goal System attempting to bypass the Executive to dispatch motor commands, write to device APIs, or modify the active World Graph.
* **State Pollution:** Permitting un-archived or orphaned subgoals to persist indefinitely in memory, exceeding the allocated 5MB RAM ceiling.
* **Circular Priorities:** Deadlocking the Executive due to cyclic dependencies or oscillating priority scores between competing goal nodes.
* **Resource Overrun:** The system blocking the primary cognitive cycle of the Executive (latency exceeding 10 ms during a single scheduling cycle).

---

## 2. Core Philosophy & Authority Rules

### Core Philosophy

#### Brain ≠ Body
The Goal System is entirely body-agnostic. It specifies goals in terms of abstract entity states, topological relations, and system constraints. It does not know or care if the target body is a physical robotic actuator, a laptop operating system window manager, or a cloud-hosted server container.

#### Brain ≠ Device
The Goal System does not access device features, system drivers, or local hardware resources. It calculates goal relationships and priorities mathematically, depending only on standard platform-agnostic structures.

#### Brain ≠ Cloud
The Goal System is cloud-optional. All goal storage, prioritization, and hierarchy checks occur in-memory on the local host. Network and cloud endpoints are treated as external synchronization targets managed by the Mind layer; the Goal System operates locally and degrades to offline mode automatically.

#### One Brain → Multiple Bodies & Sessions (Forest Support)
The Goal System supports concurrent goal structures for multiple body configurations and distinct brain sessions. To support multi-agent collaboration, multi-device deployments, and segregated execution streams, the registry organizes goals as a **Forest** (a collection of disjoint trees) rather than a single global tree.

#### Decoupled Authorities Table

| Subsystem | Primary Authority | Modifies World Graph | Modifies Goals | Modifies Memory | Executes Actions |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **World Model** | Truth Authority | **YES** | NO | NO | NO |
| **Executive** | Decision Authority | LIMITED | **YES** | **YES** | **YES** |
| **Prediction Engine**| Hypothesis Authority| NO | NO | NO | NO |
| **Goal System** | Intent Authority | **NO** | **YES** | **NO** | **NO** |
| **Long-Term Memory**| Memory Authority | NO | NO | **YES** | NO |

### Strict Authority Rules

> [!IMPORTANT]
> **The Goal System possesses Intent Authority, not Decision or Execution Authority.**
> It manages the structural relationships and relative priorities of the agent's intentions. It cannot command the body, allocate hardware resources, or write to external databases.

#### Prohibited Operations (Goal System CANNOT)
* **Modify the World Graph:** Prohibited from inserting, deleting, or editing nodes and edges in the World Model.
* **Execute Actions:** Prohibited from constructing motor vectors, executing system calls, or communicating with hardware.
* **Altering Memory Databases:** Prohibited from writing directly to Long-Term Memory storage files or editing active Working Memory focus matrices.
* **Self-Activation:** Prohibited from forcing the Executive to select a goal. The Executive holds the final Decision Authority to choose and execute goals.
* **Direct Network Access:** Prohibited from making remote API calls to cloud services, LLMs, or value aligners.

#### Allowed Operations (Goal System MAY ONLY)
* **Read World Graph Snapshots:** Ingest read-only snapshots of the World Model to evaluate goal validation and completion metrics.
* **Read Prediction Projections:** Ingest prediction matrices to verify goal feasibility and detect conflicts.
* **Mutate Internal Goal State:** Maintain and modify the Goal Registry, Goal Trees, priorities, and lifecycles.
* **Serve Goal Sets:** Return active, candidate, and prioritized goals to the Executive.
* **Publish Goal Events:** Broadcast structural changes, completion events, and exceptions to registered hooks and cycle monitors.

---

## 3. Inputs & Outputs

The Goal System operates as a bounded cognitive processor, interacting with neighboring subsystems strictly via immutable inputs and outputs.

```
                  INPUTS (Read-Only)
┌─────────────────────────────────────────────────────┐
│  • WorldSnapshot (World Model)                      │
│  • PredictionResult (Prediction Engine)             │
│  • CognitiveCycleBudget (Executive)                 │
│  • ActiveWorkspaceFocus (Working Memory)            │
│  • GoalTemplates & History episodic logs (LTM)      │
│  • IdentityVector & Values (Identity System)        │
└──────────────────────────┬──────────────────────────┘
                           │
                           ▼
                 ┌───────────────────┐
                 │    Goal System    │
                 └─────────┬─────────┘
                           │
                           ▼
                 OUTPUTS (Immutable)
┌─────────────────────────────────────────────────────┐
│  • GoalSet (All registered goals/forests)           │
│  • ActiveGoal (The running goal selection)          │
│  • CandidateGoals (Goals eligible for activation)   │
│  • GoalPriorityList (Ordered goals)                 │
│  • GoalContext (Reality snapshot bound to a goal)   │
│  • GoalProgress (Quantitative track records)        │
│  • GoalCompletionEvents (Outcome broadcasts)        │
└─────────────────────────────────────────────────────┘
```

### Inputs (Read-Only)

1. **WorldSnapshot (`WorldSnapshot`):** The current, synchronized state of reality represented as a read-only entity-relationship graph. Used to verify constraints and measure progress.
2. **PredictionResult (`PredictionResult`):** Probabilistic future trajectories generated by the Prediction Engine. Used to evaluate goal feasibility and preemptively identify conflicts.
3. **CognitiveCycleBudget (`GoalBudget`):** Operational constraints (latency limits, depth boundaries) sent by the Executive at the start of each cognitive cycle.
4. **ActiveWorkspaceFocus (`WorkingMemoryFocus`):** The current nodes of focus inside Working Memory, allowing the Goal System to dynamically boost the priority of goals aligned with active attention.
5. **GoalTemplates (`GoalTemplate`):** Historical structures and schema configurations retrieved from LTM to instantiate common subgoal structures.
6. **IdentityVector (`IdentityVector`):** Constraints and alignment indices representing the agent's core identity, bounds, and user directives (for future integration).

### Outputs (Immutable Data Models)

1. **GoalSet (`GoalSet`):** The complete snapshot of the goal hierarchy, containing all active, pending, and suspended goal trees organized inside the forest registry.
2. **ActiveGoal (`ActiveGoal`):** The goal currently selected by the Executive for execution, containing its current constraints and context.
3. **CandidateGoals (`CandidateGoals`):** A collection of validated, prioritized goals that are eligible for activation in the current cycle.
4. **GoalPriorityList (`GoalPriorityList`):** An ordered sequence of goals, indexed by a fused priority score, representing the optimal focus sequence.
5. **GoalContext (`GoalContext`):** The specific subset of the World Model and Prediction matrices relevant to the tracking and execution of a specific goal.
6. **GoalProgress (`GoalProgress`):** Structured tracking data showing percentage completion, milestone fulfillment, and error distance.
7. **GoalCompletionEvents (`GoalEvent`):** Event envelopes emitted when a goal transitions to a terminal state (`COMPLETED`, `FAILED`, `CANCELLED`, `EXPIRED`, `ABORTED`, `ARCHIVED`).

---

## 4. Modular Subsystem Layout

The Goal System is located in `systems/goal/` and organized into decoupled modules, enforcing strict boundary isolation:

```
systems/goal/
│
├── __init__.py                # Package initialization, exports public interfaces
├── system.py                  # GoalSystem main orchestrator
├── exceptions.py              # Subsystem-specific custom exceptions
├── interfaces.py              # Segregated abstract interfaces
├── models.py                  # Immutable data transfer models and Enums
│
├── manager.py                 # GoalManager: Coordinates lifecycle and schedules
├── registry.py                # GoalRegistry: Thread-safe in-memory database of goals (forest)
├── hierarchy.py               # GoalHierarchy: Manages and validates tree/forest structures
├── planner.py                 # GoalPlanner: Decomposes high-level goals into subgoals
│
├── scheduler.py               # GoalScheduler: Determines execution windows
├── arbiter.py                 # GoalArbiter: Resolves logical/resource conflicts
├── prioritizer.py             # GoalPrioritizer: Dynamically calculates priority scores
├── validator.py               # GoalValidator: Enforces structural invariants
│
├── tracker.py                 # GoalProgressTracker: Monitors milestone states
├── completion.py              # GoalCompletionManager: Evaluates success/failure/terminal criteria
├── history.py                 # GoalHistory: Capped ring buffer of past goal records
│
├── config.py                  # GoalConfig: Tuning parameters and limits
├── budget.py                  # GoalBudgetManager: Resource footprint compliance
└── hooks.py                   # GoalHooksRegistry: Manages cognitive callbacks
```

### Module Responsibilities

* **`system.py` (`GoalSystem`):** Implements `IGoalSystem`. Acts as the top-level API endpoint for the Executive. Orchestrates the execution sequence of internal modules, ensures transaction safety, and broadcasts lifecycle changes.
* **`exceptions.py`:** Defines custom exceptions, preventing the leakage of general errors. Includes `GoalConflictError`, `GoalHierarchyError`, `GoalValidationError`, and `GoalBudgetExceededError`.
* **`interfaces.py`:** Declares the abstract contracts (e.g., `IGoalManager`, `IGoalRegistry`, `IGoalPrioritizer`) to decouple implementation from external dependencies.
* **`models.py`:** Houses all immutable data models, Enums, and structure wrappers.
* **`manager.py` (`GoalManager`):** Coordinates goal transitions, registers new goals, triggers updates, and acts as the central state-machine runner.
* **`registry.py` (`GoalRegistry`):** A thread-safe, in-memory store containing the current active goal forest. Supports query filters by ID, session, creator, status, and associated entity contexts.
* **`hierarchy.py` (`GoalHierarchy`):** Ensures structural rules within the goal forest (e.g., acyclicity, depth limits, parent-child inheritance of constraints, single-root forest boundaries).
* **`planner.py` (`GoalPlanner`):** Analyzes high-level goals and breaks them down into subgoals or milestones using World Model snapshots.
  > [!IMPORTANT]
  > **The division of planning authority is strictly bound: The Goal Planner proposes subgoals; the Executive approves the proposed tree; and the Decision Engine selects them for active execution.**
* **`scheduler.py` (`GoalScheduler`):** Allocates evaluation cycles to goals, determines deadline proximity, and flags goals that must execute or undergo immediate re-evaluation.
* **`arbiter.py` (`GoalArbiter`):** Identifies resource conflicts (e.g., two goals requiring the same physical body or local screen focus) and logical contradictions (e.g., goal A requires file open, goal B requires file deleted). Applies inhibition and resolution metrics.
* **`prioritizer.py` (`GoalPrioritizer`):** Calculates priority scores dynamically. Fuses importance, urgency (temporal constraints), resource costs, and Working Memory attention factors into a normalized score.
* **`validator.py` (`GoalValidator`):** Enforces semantic rules on goals (e.g., checking if the success condition is logically sound and that constraints do not contradict).
* **`tracker.py` (`GoalProgressTracker`):** Evaluates goal completion parameters against World Model snapshots. Calculates the numerical progress state and distance to targets.
* **`completion.py` (`GoalCompletionManager`):** Evaluates terminal states (completed, failed, cancelled, expired, aborted), performs cleanup, processes outcome payloads, and propagates completion statuses up the hierarchy.
* **`history.py` (`GoalHistory`):** Records past goal execution results, lifecycles, and failure details in a memory-bounded ring buffer for diagnostics and learning feedback.
* **`config.py` (`GoalConfig`):** Holds configuration settings such as maximum depth limits, queue dimensions, priority weights, and cache sizes.
* **`budget.py` (`GoalBudgetManager`):** Monitors computational metrics (CPU time, RAM footprint, recursion depth) used by the Goal System, enforcing graceful degradation if limits are exceeded.
* **`hooks.py` (`GoalHooksRegistry`):** Coordinates callback endpoints executed during goal state transitions, allowing future phases to intercept lifecycles safely.

---

## 5. Data Models

All models are immutable dataclasses, using strict type declarations and frozen construction. They contain no business logic or external APIs.

```python
import time
from dataclasses import dataclass, field
from enum import Enum, auto
from typing import Tuple, Dict, Any, Optional
from uuid import UUID, uuid4

class GoalStatus(Enum):
    CREATED = auto()       # Instantiated, not yet verified
    VALIDATED = auto()     # Passed structural and constraint validation
    PENDING = auto()       # Queued in the registry, awaiting activation
    ACTIVE = auto()        # Currently selected and pursued by the Executive
    SUSPENDED = auto()     # Execution paused due to arbitration or priority shift
    COMPLETED = auto()     # Terminal state: Success criteria satisfied
    FAILED = auto()        # Terminal state: Failure criteria met (non-temporal)
    CANCELLED = auto()     # Terminal state: Manually cancelled by the operator/user
    EXPIRED = auto()       # Terminal state: Time constraint or deadline exceeded
    ABORTED = auto()       # Terminal state: Stopped due to resource/arbitration failure or policy violations
    ARCHIVED = auto()      # Flushed from active memory to Long-Term Memory

class ConflictResolutionStrategy(Enum):
    SUSPEND_LOW_PRIORITY = auto()
    ABORT_LOW_PRIORITY = auto()
    QUEUE_SEQUENTIAL = auto()
    INHIBIT_MUTUAL = auto()

@dataclass(frozen=True)
class GoalBudget:
    """
    Allocated computational resources for the Goal System in a cognitive cycle.
    """
    max_latency_ms: float = 5.0
    max_memory_mb: float = 5.0
    max_recursion_depth: int = 8
    enable_cache: bool = True

@dataclass(frozen=True)
class GoalConfig:
    """
    Subsystem-wide limits and execution configuration parameters.
    """
    max_active_goals: int = 10
    max_total_goals: int = 500
    max_hierarchy_depth: int = 10
    history_buffer_size: int = 1000
    evaluation_frequency_hz: float = 10.0

@dataclass(frozen=True)
class GoalConstraint:
    """
    Mandatory boundary conditions attached to a goal.
    """
    constraint_id: UUID = field(default_factory=uuid4)
    deadline_timestamp: Optional[float] = None
    max_execution_time_sec: Optional[float] = None
    target_device_ids: Tuple[UUID, ...] = ()
    precondition_goal_ids: Tuple[UUID, ...] = ()  # Goals that must complete first
    resource_budget_caps: Dict[str, float] = field(default_factory=dict)

@dataclass(frozen=True)
class GoalPriority:
    """
    Multi-dimensional priority breakdown of a goal, including Phase 9 integration placeholders.
    """
    base_importance: float  # Value-system driven importance [0.0, 1.0]
    urgency: float          # Time-sensitive pressure [0.0, 1.0]
    resource_cost: float    # Computation/physical effort penalty [0.0, 1.0]
    wm_bias: float          # Working Memory attention boost [0.0, 1.0]
    
    # Phase 9 Value System Alignment Placeholders
    value_score: float = 0.5   # Estimated utility/payoff score [0.0, 1.0]
    ethics_score: float = 1.0  # Constraint compliance alignment index [0.0, 1.0]
    risk_score: float = 0.0    # Security threat/failure penalty score [0.0, 1.0]
    
    fused_score: float      # Final calculated scalar priority

@dataclass(frozen=True)
class GoalContext:
    """
    Environmental parameters and entity states relevant to a specific goal.
    """
    creation_world_version: int
    target_entity_ids: Tuple[UUID, ...] = ()
    expected_relationship_edges: Tuple[str, ...] = ()
    predicted_future_ids: Tuple[UUID, ...] = ()  # Verified prediction timelines

@dataclass(frozen=True)
class GoalProgress:
    """
    Real-time progress representation of a goal.
    """
    percent_complete: float = 0.0          # [0.0, 100.0]
    completed_milestones: int = 0
    total_milestones: int = 0
    error_distance_vector: Tuple[float, ...] = ()
    last_update_timestamp: float = field(default_factory=time.time)

@dataclass(frozen=True)
class GoalResult:
    """
    The final terminal outcome of a goal.
    """
    outcome_status: GoalStatus  # Must be COMPLETED, FAILED, CANCELLED, EXPIRED, or ABORTED
    completion_timestamp: float
    outcome_payload: Dict[str, Any] = field(default_factory=dict)
    failure_reason: Optional[str] = None
    metrics_summary: Dict[str, Any] = field(default_factory=dict)

@dataclass(frozen=True)
class Goal:
    """
    The core representation of an agent's objective.
    Identified by coordinates mapping creator, session, and version for distributed sync.
    """
    goal_id: UUID = field(default_factory=uuid4)          # ID of the goal node
    creator_id: UUID = field(default_factory=uuid4)       # ID of the human operator or parent agent context
    session_id: UUID = field(default_factory=uuid4)       # ID of the active cognitive session boundary
    goal_version: int = 1                                 # Version counter for conflict synchronization
    name: str = ""
    description: str = ""
    status: GoalStatus = GoalStatus.CREATED
    priority: GoalPriority = field(default_factory=lambda: GoalPriority(0.5, 0.0, 0.1, 0.0, fused_score=0.5))
    constraints: GoalConstraint = field(default_factory=GoalConstraint)
    context: GoalContext = field(default_factory=lambda: GoalContext(0))
    progress: GoalProgress = field(default_factory=GoalProgress)
    result: Optional[GoalResult] = None
    created_at: float = field(default_factory=time.time)
    updated_at: float = field(default_factory=time.time)

@dataclass(frozen=True)
class GoalNode:
    """
    Wraps a goal to represent its location inside a tree hierarchy.
    """
    goal: Goal
    parent_id: Optional[UUID] = None
    child_ids: Tuple[UUID, ...] = ()
    depth: int = 0

@dataclass(frozen=True)
class GoalTree:
    """
    A single rooted tree of goals within a forest, representing a directed acyclic hierarchy.
    """
    tree_id: UUID = field(default_factory=uuid4)
    root_id: UUID
    nodes: Dict[UUID, GoalNode] = field(default_factory=dict)

@dataclass(frozen=True)
class GoalCandidate:
    """
    A newly proposed goal awaiting validation.
    """
    candidate_id: UUID = field(default_factory=uuid4)
    proposed_goal: Goal
    proposed_parent_id: Optional[UUID] = None

@dataclass(frozen=True)
class GoalSet:
    """
    The complete active set of goal trees (representing a Goal Forest) in memory.
    Supports multi-agent and multi-session separation.
    """
    version_id: int
    trees: Dict[UUID, GoalTree] = field(default_factory=dict)
    orphan_nodes: Tuple[GoalNode, ...] = ()

@dataclass(frozen=True)
class GoalPriorityList:
    """
    A sorted list of goals optimized for Executive selection.
    """
    timestamp: float
    ordered_goal_ids: Tuple[UUID, ...] = ()
    priority_scores: Tuple[float, ...] = ()

@dataclass(frozen=True)
class GoalHistory:
    """
    A diagnostic record of a goal's historical lifecycle transitions.
    """
    goal_id: UUID
    status_transitions: Tuple[Tuple[GoalStatus, float], ...] = ()
    evaluations_count: int = 0

@dataclass(frozen=True)
class GoalEvent:
    """
    An event representing a change in the goal subsystem, annotated with cycle tracking.
    """
    event_id: UUID = field(default_factory=uuid4)
    cycle_id: int = 0                                     # Monotonically increasing canonical cognitive cycle ID
    timestamp: float = field(default_factory=time.time)
    event_type: str = "goal_state_transition"
    goal_id: UUID
    previous_status: Optional[GoalStatus] = None
    new_status: GoalStatus
    metadata: Dict[str, Any] = field(default_factory=dict)

@dataclass(frozen=True)
class GoalStatistics:
    """
    Subsystem-level runtime performance statistics.
    """
    total_goals_created: int = 0
    total_goals_completed: int = 0
    total_goals_failed: int = 0
    total_goals_cancelled: int = 0
    total_goals_expired: int = 0
    total_goals_aborted: int = 0
    average_completion_time_sec: float = 0.0
    budget_exceeded_count: int = 0
    conflict_count: int = 0
    mean_arbitration_latency_ms: float = 0.0
    p95_arbitration_latency_ms: float = 0.0
    max_arbitration_latency_ms: float = 0.0
    active_goal_count: int = 0
```

---

## 6. Goal Lifecycle

Goals trace a deterministic state transition machine managed by the `GoalManager` and enforced by `GoalValidator`. Direct mutations are prohibited; every transition outputs a new immutable state instance.

```
       [Candidate Goal]
              │
              ▼
          ┌───────┐
          │Create │
          └───┬───┘
              │
              ▼
         ┌──────────┐
   ┌────►│ Validate │
   │     └────┬─────┘
   │          │
   │          ▼
   │    ┌──────────┐
   │    │Prioritize│
   │    └─────┬────┘
   │          │
   │          ▼
   │     ┌────────┐
   │     │Pending │
   │     └────┬───┘
   │          │ (Executive Activation)
   │          ▼
   │     ┌────────┐
   │     │ Active │◄───────────────────────────────────┐
   │     └────┬───┘                                    │
   │          │                                        │
   │          ├───[Resource Conflict]─────────────────►┌─────────┐
   │          │                                        │Suspended│
   │          └───[Context Restored]◄──────────────────└─────────┘
   │          │
   │          ▼
   │     ┌────────┐
   │     │ Track  │
   │     └────┬───┘
   │          │
   │          ▼
   │     ┌────────┐
   │     │ Update ├────────────────────────────────────┘
   │     └────┬───┘
   │          │
   │          ├───[Success Criteria Met]──────────────► [COMPLETED]
   │          │                                             │
   │          ├───[Failure Conditions Met]────────────► [FAILED]
   │          │                                             │
   │          ├───[Manual Cancellation]───────────────► [CANCELLED]
   │          │                                             │
   │          ├───[Deadline / Duration Limit Met]─────► [EXPIRED]
   │          │                                             │
   │          └───[Arbitration / Safety Abort]────────► [ABORTED]
   │                                                        │
   │                                                        ▼
   └─────────────────────────────────────────────────── [Archive]
```

### Lifecycle Phases

1. **Create:** A new `GoalCandidate` is formulated by the `GoalPlanner` (using high-level directives) or injected directly by the Executive. Synchronization parameters (`GoalID`, `CreatorID`, `SessionID`, `GoalVersion`) are registered, and status is set to `CREATED`.
2. **Validate:** The `GoalValidator` checks the goal against structural rules (e.g., ensuring no circular subgoals are created) and semantic boundaries. If verification fails, a `GoalValidationError` is thrown. On success, status moves to `VALIDATED`.
3. **Prioritize:** The `GoalPrioritizer` evaluates the goal's relative importance, timing rules, resource footprints, and attention factors. It assigns a multi-dimensional `GoalPriority`. The goal status is promoted to `PENDING`.
4. **Activate:** The Executive reviews the priority list, resolves local resource availability, and selects the goal for execution. The status changes to `ACTIVE`. It becomes the system's `ActiveGoal`.
5. **Track:** The `GoalProgressTracker` monitors progress on every cognitive cycle, measuring distances between actual states in the World Model and target goal parameters.
6. **Update:** Priority scores and constraints are dynamically adjusted based on changing world context and prediction matrices. If subgoals are fulfilled or new tasks are required, the tree is updated.
7. **Suspend:** If the `GoalArbiter` detects resource contention or a higher-priority goal takes precedence, the active goal is temporarily paused, moving to `SUSPENDED`.
8. **Resume:** Once resource bottlenecks are resolved or context changes favor the goal, the status returns to `ACTIVE`.
9. **Complete:** The `GoalCompletionManager` evaluates and commits the goal to one of the following terminal states:
   * **`COMPLETED`:** The success criteria are validated.
   * **`FAILED`:** Logical target conditions fail or become unreachable (excluding temporal triggers).
   * **`CANCELLED`:** Aborted manually by an operator or user instruction.
   * **`EXPIRED`:** The absolute deadline timestamp or maximum execution duration limit is crossed.
   * **`ABORTED`:** Stopped by internal safety checks, resource limitations, or severe conflicts.
10. **Archive:** The terminal result (`GoalResult`) is written. The goal node is decoupled from the active tree/forest and passed to the `GoalHistory` buffer. The Memory subsystem copies the record to Long-Term Memory, freeing up active registry allocations.

---

## 7. Subsystem Integrations

The Goal System communicates with frozen subsystems using standard interface protocols.

### Executive Integration

The Executive is the sole **Decision Authority**. The Goal System acts as the **Intent Authority**.

```
  Executive Subsystem                       Goal System
┌─────────────────────┐               ┌─────────────────────┐
│                     ├─GetGoalList──►│                     │
│                     │◄─GoalSet──────┤                     │
│                     │               │                     │
│ Select Active Goal  │               │                     │
│                     ├─ActivateGoal─►│ Move Status to      │
│                     │               │ ACTIVE              │
│                     │               │                     │
│ Construct Action    │               │                     │
│ Sequence & Execute  │               │                     │
│                     ├─QueryStatus──►│ Calculate progress  │
│                     │◄─GoalProgress─┤ and check metrics   │
└─────────────────────┘               └─────────────────────┘
```

1. **Querying Goals:** The Executive queries `GoalSystem.get_priority_list()` at the beginning of cognitive decision windows to determine candidate options.
2. **Decision Control:** The Executive decides which goals to activate, suspend, or terminate. The Goal System updates statuses only upon receiving explicit directives from the Executive.
3. **Execution Separation (Authority Boundary):** The Goal System never generates action plans, commands motor loops, or selects tool APIs. It only provides the success criteria; the Executive plans the specific steps to meet them.
4. **Planning Divide:** The absolute division of planning authority is strictly: **Goal Planner proposes, Executive approves, Decision Engine selects.**

### World Model Integration

The Goal System maintains a strictly read-only relationship with the World Model.

```
       ┌────────────────────────┐
       │      Goal System       │
       └───────────┬────────────┘
                   │
                   ├─GetWorldSnapshot(version)
                   ▼
       ┌────────────────────────┐
       │   World Model Graph    │ (Read-Only)
       └────────────────────────┘
```

1. **Truth Verification:** The `GoalProgressTracker` reads immutable snapshots of the Spatio-Temporal Graph to evaluate state transitions. For example, to verify the goal *"File X backed up to Directory Y"*, it checks the existence of graph edges representing that relationship.
2. **Preconditions Evaluation:** Before a pending goal is activated, the tracker reads entity attributes to verify if prerequisites are met.
3. **Zero Mutation Invariant:** Under no circumstances does the Goal System write, edit, or commit updates to the World Model.

### Prediction Integration

The Goal System integrates with the Prediction Engine to evaluate possible future trajectories against target conditions.

```
       ┌────────────────────────┐
       │      Goal System       │
       └───────────┬────────────┘
                   │
                   ├─QueryPrediction(snapshot)
                   ▼
       ┌────────────────────────┐
       │   Prediction Engine    │ (Hypotheses)
       └────────────────────────┘
```

1. **Feasibility Verification:** The `GoalPlanner` passes proposed subgoals and constraints to the Prediction Engine. If predictions show that a target state is unreachable with a confidence level higher than a target threshold, the planner flags the candidate goal as infeasible.
2. **Predictive Conflict Resolution:** The `GoalArbiter` evaluates predicted futures to identify upcoming resource conflicts (e.g., predicting that network capacity will be exhausted at $+5.0$s) and preemptively reschedules or suspends lower-priority goals before conflicts occur.

---

## 8. Resource Budget & Constraints

The Goal System must run efficiently on low-resource devices, conforming to strict operational limits.

### Computational Budgets

* **RAM Overhead:** The total memory footprint of the Goal Registry and active goal trees must remain below **5.0 MB**. All history beyond configured sizes must be deleted or pushed to LTM.
* **CPU Execution Bounds:**
  * **Standard Cycles (Prioritization, Arbitration, Tracking):** Must execute in under **5.0 ms** on low-end hardware.
  * **Planning Cycles (Decomposition and Constraint Verification):** Must execute in under **15.0 ms**.
* **Recursion Guard:** Strict depth limit of **8 levels** during tree traversals (prioritization and validation) to prevent stack overflows.

### Threading & Concurrency Model

* **Lock-Free Reads:** Reads from the `GoalRegistry` (e.g., status queries from the Executive) must use immutable snap-shots, allowing lock-free parallel access.
* **Single-Writer Thread:** All modifications to the `GoalRegistry` (updates to status, priorities, or hierarchy) are routed through a single-writer thread pool, ensuring atomic commits and preventing race conditions.
* **Non-Blocking Queue:** Commands from the Executive are buffered in a thread-safe priority queue (`GoalCommandQueue`) to avoid blocking the main cognitive orchestrator.

### Graceful Degradation

If the `GoalBudgetManager` detects resource constraints or CPU latency spikes:

1. **Reduce Evaluation Rates:** The registry evaluation frequency is reduced from the standard 10 Hz down to a minimum of 1 Hz.
2. **Prune Tree Traversals:** Dynamic priority updates are skipped for deep subgoals (depth $> 3$), updating only high-level parent priorities.
3. **Limit Candidate Evaluations:** The prioritizer truncates its calculations, returning only the top 5 candidate goals.
4. **Disable Predictive Checks:** The scheduler stops querying prediction hypotheses, relying only on current World Model states.

---

## 9. Verification Requirements

To satisfy the Cognitive Verification Standard (CVS), the Goal System must pass a multi-level verification pipeline.

### 1. Functional Verification
* **Goal Creation:** Verify that instantiating goals generates unique synchronization-friendly ID matrices (GoalID, CreatorID, SessionID, GoalVersion) and correct initial statuses.
* **Lifecycle Transitions:** Test all state-machine transitions, verifying that illegal transitions (e.g., directly from `CREATED` to `COMPLETED` without validation) throw exceptions.
* **Hierarchy Integrity:** Verify that trying to add a subgoal that creates a loop (e.g., A is parent of B, B is parent of A) is blocked and throws a `GoalHierarchyError`. Ensure the Forest representation cleanly segments multiple disjoint trees.

### 2. Architectural Verification
* **Zero Dependency Cycles:** Ensure the subsystem does not import concrete implementations of other subsystems.
* **Interface Compliance:** Check that all communications occur via interfaces defined in `interfaces.py`.
* **Zero Mutation Invariant:** Verify that reading the World Graph or Prediction results does not alter their states.

### 3. Runtime Verification
* **Thread Safety:** Test simultaneous read and write actions on the Goal Registry, ensuring no data races or corruptions.
* **Deadlock Recovery:** Verify that competing requests from different threads resolve cleanly.
* **Transaction Rollback:** Test that if a write operation fails halfway, the Goal Registry rolls back completely to its previous state.

### 4. Integration Verification
* **Executive Integration Loop:** Verify that the Executive-Goal request-response loop completes within the 5 ms limit.
* **World Model Validation:** Test that progress checks correctly read World Model state snapshots.

### 5. Cognitive Verification
* **Priority Consistency:** Verify that goals aligned with active Working Memory focus nodes are prioritized correctly.
* **Goal Success Consistency:** Ensure goal completions are recorded only when the corresponding World Model states match success conditions.

### 6. Stress Verification
* **High Density Scaling:** Test performance with 500 active goal nodes, ensuring memory stays under 5MB and latencies under 5ms.
* **Deep Nesting:** Verify that trees nested to the maximum depth of 10 do not cause stack overflows or performance spikes.

### 7. Production Verification
* **Code Purity:** Ensure no placeholder code, `TODO` comments, or direct `print()` statements exist in the codebase.

### 8. Red Team Verification
* **Hierarchy Invalidation Attacks:** Attempt to inject conflicting goal nodes to cause priority loops.
* **Memory Exhaustion:** Attempt to flood the registry with new candidate goals, verifying that the budget manager prunes excess candidates.

---

## 10. Future Compatibility

The Phase 8 Goal System is designed to integrate with upcoming phases without breaking existing contracts.

* **Phase 9 Value System:** The `GoalPrioritizer` integrates with the Value System. The fields (`value_score`, `ethics_score`, `risk_score`) in `GoalPriority` map directly to utility indices calculated by the Value System.
* **Phase 10 Learning:** The `GoalHistory` ring buffer exposes historical outcomes, allowing future learning modules to adjust priority heuristics based on success and failure records.
* **Phase 11 Decision Intelligence:** Exposes interfaces to let cognitive planners build predictive goal-attainment structures.
* **Phase 12 Identity:** Integrates the `IdentityVector` constraint to ensure generated goals align with the agent's core values.
* **Phase 13 Language:** Provides semantic endpoints so natural language commands can be compiled into structured `GoalCandidate` trees.
* **Phase 14 Integration:** Supports distributed session contexts and forest-based segments, allowing multiple agents to coordinate shared goal structures.
