# Document 09 — Universe #1 World Model Specification (Version 1.0)

---

# Status

**DRAFT V1.0 — RELEASE FOR REVIEW**

---

## 1. Purpose & Vision

### Subsystem Mission
The primary mission of the World Model (Phase 6) is to build, maintain, and serve as the single, persistent, multi-layered internal representation of reality for the Universe #1 Brain. While Perception operates as an instantaneous transducer converting raw sensor inputs into scene frames, the World Model synthesizes these frames across time, resolving conflicts, tracking entities out of direct sight, maintaining belief networks, and formatting context layers to support executive planning, attention bias, working memory workspace binding, prediction, and learning.

```
       ┌────────────────────────┐
       │   PerceivedReality     │ (From Perception - Instaneous)
       └───────────┬────────────┘
                   │
                   ▼
       ┌────────────────────────┐
       │    World Model         │ ◄─── LTM Schema & Context Sync
       │  (State, Space, Time)  │
       └───────────┬────────────┘
                   ├──────────────────────────┐
                   ▼                          ▼
       ┌────────────────────────┐  ┌────────────────────────┐
       │    Working Memory      │  │    Prediction / Goals  │
       │   (Active Workspace)   │  │   (Cognitive Cycle)    │
       └────────────────────────┘  └────────────────────────┘
```

### Vision
To enable the Brain to achieve true environmental permanence and deep contextual understanding. The World Model ensures that when an object, human, application window, or logical concept is no longer actively perceived, it is not forgotten. It remains tracked as an entity with estimated spatial decay, continuous temporal history, and updating belief attributes. This subsystem is independent of client devices, operating systems, or sensor configurations, establishing a robust semantic graph of the agent's universe.

### Success Criteria
* **Spatiotemporal Continuity:** Successfully tracks moving entities under brief occlusions (e.g. webcam view lost for <10 seconds) without generating new UUIDs.
* **Deterministic Resolution:** Always resolves overlapping, multi-sensor perceptions of the same entity to a single resolved entity representation.
* **Sub-10ms Context Queries:** Average graph search and retrieval time for local contexts remains under 10ms to prevent blocking the Executive orchestrator.
* **Complete Independence:** Changes to physical camera hardware, robot chassis, or local desktop applications do not affect the representation API of the World Model.

### Failure Criteria
* **Identity Fragmentation:** Generating multiple UUIDs for the same entity during continuous observation due to minor sensor variance.
* **State Pollution:** Accumulation of ghost entities or un-evicted decaying nodes leading to memory footprint expansion exceeding the 50MB allocation threshold.
* **Orchestration Blocking:** Lock contention or transaction latency exceeding 25ms during simultaneous read/write cycles.
* **Unresolved Contradictions:** Allowing logically contradictory beliefs (e.g. an application window is simultaneously in the foreground and minimized) to coexist without raising a conflict resolution event.

---

## 2. World Model Philosophy

### Reality vs Observation
Reality is the external universe, containing objects, agents, files, and physical laws. Observations are the noisy, transient snapshots captured by sensors and processed by Perception. The World Model is *never* directly connected to reality; it constructs an internal representation based on observations. Observations have short lifetimes, while the World Model synthesizes observations into persistent entities.

### Reality vs Belief
A belief is an internal assertion about the state of reality, annotated with confidence values and evidence lists. The World Model is fundamentally a **Belief Network** rather than a database of static truths. Every node and edge in the World Model represents a belief, whose validity is continuously updated as new observations arrive.

### Reality vs Memory
* **World Model:** The live, active representation of the *current* state of the environment, including immediately relevant context and decay trackers.
* **Long-Term Memory (LTM):** The archival repository containing semantic schemas, episodic traces of past cycles, and historical snapshots of the World Model. The World Model retrieves schemas from LTM to interpret current entities and flushes inactive entities to LTM.

### Reality vs Prediction
The World Model represents the *present* (and immediate past). The Prediction system uses the World Model as its starting state, running simulations to project future states. The World Model evaluates these predictions against incoming observations to update its belief scores.

### Epistemic Belief States
The World Model maps entity existence belief across a deterministic lifecycle based on confidence levels:
* **Observed:** Confirmed by fresh active observation (Confidence $> 0.8$).
* **Confirmed:** Verified multiple times, stable state (Confidence $0.6 < C \le 0.8$).
* **Likely Exists:** Not currently observed, but highly probable (Confidence $0.4 < C \le 0.6$).
* **Temporarily Missing:** Unobserved for a decay interval, potentially displaced (Confidence $0.2 < C \le 0.4$).
* **Inactive:** Long-term unobserved, candidate for maintenance (Confidence $\le 0.2$).
* **Archived:** Explicitly archived by Executive/Maintenance command. Excluded from decay loops.
* **Deleted:** Explicitly deleted due to confirmed destruction or user command (Never automatically deleted by decay).

### Confidence, Evidence, and Truth
* **Confidence ($C$):** A continuous value in $[0.0, 1.0]$ indicating the probability of the belief's validity.
* **Evidence ($E$):** A set of historical observation references, sensor IDs, and timestamps that justify the belief.
* **Truth:** In Universe #1, "truth" is defined as a consensus belief where confidence remains stable above the target threshold over multiple cognitive cycles.

### Creator Identity Continuity
The Creator (Identity) is permanent. The Brain survives laptop changes, phone changes, virtual servers, or future robot body shifts. Memory, goals, and core state representations must sync across all platforms while maintaining a single, consistent, continuous identity vector. The World Model acts as the core sync node for this shared state, ensuring that the same creator identity signature is verified across all device sessions.

---

## 3. Authority & Ownership

### Authority Table
Each subsystem within the Universe #1 Brain is bounded by strict read/write authorization rules when interacting with the World Model. No subsystem can bypass these access boundaries:

| Subsystem | Read Graph | Write Graph | Register Subsystems | Modify Core Identity | Mode of Access |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Perception** | YES | NO | NO | NO | Event Ingestion Stream Only |
| **Executive** | YES | LIMITED | NO | NO | Query Planner / Context Delta |
| **Working Memory** | YES | LIMITED | NO | NO | Focus Nodes / Workspace Bind |
| **Long-Term Memory** | YES | YES | NO | NO | Decay Archiver / Schema Sync |
| **Attention** | YES | NO | NO | NO | Read Saliency Targets Only |
| **Prediction** | YES | NO | NO | NO | Forward Simulator Read |
| **Learning** | YES | YES | NO | NO | Schema Update / Metric Feedback |
| **Self / Identity** | YES | NO | NO | YES | Read Spatial / Write Self-ID |
| **World Model (Self)** | YES | YES | YES | NO | Internal Orchestrator |

### Relational Boundary Limits
* **Absolute Authority:** Owning the spatio-temporal graph topology, entity UUID resolution, and relational constraints.
* **Limits of Authority:** Cannot directly execute motor commands, cannot write raw database queries to long-term memory, and cannot modify current goals (only reads them).

---

## 4. Responsibilities & Non-Responsibilities

### Responsibilities
1. Maintain the active Scene Graph of entities, attributes, and relations.
2. De-duplicate multiple sensor observations into single resolved entities.
3. Manage belief confidence levels based on fresh evidence.
4. Support spatial coordinate transforms and temporal sequences of events.
5. Maintain device and capability contexts for the current physical body.
6. Plan and optimize graph queries to return sub-10ms results.
7. Broadcast event hooks to other subsystems when critical changes occur.

### Non-Responsibilities
1. No sensory feature extraction (Perception's role).
2. No goal selection or action selection (Executive's role).
3. No long-term storage indexing of non-active context.
4. No direct execution of physical motor controls or hardware drivers.
5. **No External or Cloud API Calls:** The World Model must never communicate directly with cloud services, LLM providers (e.g. OpenAI, Anthropic, Gemini), VLM/STT/TTS API endpoints, remote network APIs, or local operating system hardware drivers. It operates purely as an in-memory cognitive engine consuming and producing structured, typed data schemas. All external communications belong exclusively to the Mind/Body layers.

---

## 5. Complete Architecture

### Overall Subsystem Layout
```mermaid
graph TD
    Perception[Perception Subsystem] -->|Scene Frame| Ingestion[Ingestion Pipeline]
    LTM[Long-Term Memory] <-->|Schema / Recall| Ingestion
    Ingestion -->|Unresolved Entities| Resolution[Entity Resolver]
    Resolution -->|Resolved Deltas| TxManager[Transaction Manager]
    TxManager -->|Atomic Write Commit| Graph[Spatio-Temporal Belief Graph]
    Graph -->|Queries| QueryPlanner[Query Planner & Optimizer]
    QueryPlanner -->|Active Workspace Snapshots| WM[Working Memory]
    Executive[Executive Subsystem] <-->|Query / Command| QueryPlanner
    Prediction[Prediction Subsystem] <-->|State Projections| Graph
    Identity[Identity / Self] <-->|Self State Sync| Graph
```

### Subsystem Hook Integration
The World Model includes formal callback hooks to interface with cognitive subsystems (Prediction, Goal System, Value System, etc.):

```python
class ICognitivePhaseHook(ABC):
    @property
    @abstractmethod
    def hook_name(self) -> str:
        pass

    @abstractmethod
    def pre_update_hook(self, snapshot: "WorldSnapshot", delta: "WorldDelta") -> None:
        """Executed before an atomic transaction commits to the graph."""
        pass

    @abstractmethod
    def post_update_hook(self, snapshot: "WorldSnapshot", delta: "WorldDelta") -> None:
        """Executed immediately after a transaction commits."""
        pass
```

---

## 6. Folder Structure

The production code layout under `systems/world_model/` contains no stub layers:

```
systems/
│
└── world_model/
    ├── __init__.py              # Package initialization, exports IWorldModel
    ├── system.py                # Concrete implementation of IWorldModelSystemV2 orchestrator
    ├── exceptions.py            # World Model specific custom exceptions
    ├── hooks_registry.py        # Manages cognitive hooks for Phase 10-15
    │
    ├── pipeline/
    │   ├── __init__.py
    │   ├── ingestion.py         # Handles SceneFrame inputs from Perception
    │   ├── resolution.py        # Performs entity matching and de-duplication
    │   ├── sync.py              # Orchestrates synchronization with LTM/WM/Self
    │   │
    │   ├── transactions/
    │   │   ├── __init__.py
    │   │   ├── transaction_manager.py  # Atomically manages graph updates
    │   │   ├── rollback.py             # Reverts entities/relationships to snapshots
    │   │   └── version_manager.py      # Increments version counters & history
    │   │
    │   └── conflict/
    │       ├── __init__.py
    │       ├── rule_engine.py          # Determines conflict resolution rules
    │       ├── resolver.py             # Logic for resolving contradictory states
    │       └── confidence.py           # Adjusts confidence timeline distributions
    │
    ├── graph/
    │   ├── __init__.py
    │   ├── core_graph.py        # Unified Graph structure holding stores
    │   ├── entity_store.py      # Entity CRUD storage
    │   ├── relationship_store.py# Relationship edges storage
    │   ├── graph_lock.py        # Re-entrant thread safety locking logic
    │   ├── spatial.py           # Coordinates, relative directions, raycasting
    │   ├── temporal.py          # Timeline tracking & recency decay equations
    │   ├── belief.py            # Evidence validation & confidence updating
    │   │
    │   └── indexes/
    │       ├── __init__.py
    │       ├── entity_index.py         # Fast ID lookup
    │       ├── relationship_index.py   # Relational edge lookup
    │       ├── spatial_index.py        # Spatially partitioned grid indices
    │       ├── temporal_index.py       # Timestamp/version indexes
    │       └── context_index.py        # Task/conversation context lookup
    │
    ├── query/
    │   ├── __init__.py
    │   ├── planner.py           # Parses queries into execution graph paths
    │   ├── optimizer.py         # Optimizes plans using indices and context
    │   ├── executor.py          # Executes optimized plan and outputs WorldResult
    │   └── cache.py             # Cache query results for sub-millisecond retrieval
    │
    └── context/
        ├── __init__.py
        ├── manager.py           # Context aggregator
        └── device_context.py    # Monitors active Device ID, Capabilities, Session, Network, Current Active Body
```

---

## 7. Interfaces

All public interfaces are defined in `interfaces/system_interfaces.py`.

```python
from abc import ABC, abstractmethod
from typing import List, Tuple, Dict, Any, Optional
from uuid import UUID
from enum import Enum
from models.cycle_models import (
    CognitiveInfo, PerceivedReality, WorldSnapshot, WorldUpdate,
    WorldQuery, WorldResult, WorldDelta, Entity, Relationship, Observation
)

class IWorldModel(ICognitiveSystem):
    @property
    @abstractmethod
    def name(self) -> str:
        """Returns the canonical name: 'world_model'."""
        pass

    @abstractmethod
    def initialize(self) -> None:
        """Allocates memory, constructs core graph, and starts decay loops."""
        pass

    @abstractmethod
    def update(self, perception_scene: PerceivedReality) -> WorldDelta:
        """Ingests, resolves, and commits the latest scene changes."""
        pass

    @abstractmethod
    def query(self, request: WorldQuery) -> WorldResult:
        """Routes query request through Planner and execution pipeline."""
        pass

    @abstractmethod
    def get_snapshot(self) -> WorldSnapshot:
        """Generates an immutable snapshot of the active world graph."""
        pass

    @abstractmethod
    def rollback_to_version(self, version_id: int) -> WorldSnapshot:
        """Rollbacks the active world state to a target historical version ID."""
        pass

    @abstractmethod
    def register_phase_hook(self, hook: "ICognitivePhaseHook") -> None:
        """Registers a cognitive system hook for update synchronization."""
        pass

    @abstractmethod
    def shutdown(self, wait: bool = True) -> None:
        """Saves states, releases locks, and flushes to LTM."""
        pass


class IQueryPlanner(ABC):
    @abstractmethod
    def plan(self, query: WorldQuery) -> "QueryExecutionPlan":
        """Generates a structured traversal path for the search."""
        pass

    @abstractmethod
    def optimize(self, plan: "QueryExecutionPlan") -> "OptimizedExecutionPlan":
        """Applies context-based index optimizations to minimize graph steps."""
        pass

    @abstractmethod
    def execute(self, plan: "OptimizedExecutionPlan", graph: Any) -> WorldResult:
        """Runs optimization traversal and compiles the result."""
        pass


class ITransactionManager(ABC):
    @abstractmethod
    def begin_transaction(self) -> UUID:
        """Starts a transaction scope returning a unique Tx ID."""
        pass

    @abstractmethod
    def commit_transaction(self, tx_id: UUID, delta: WorldDelta) -> bool:
        """Atomically applies changes, bumps version, and releases write locks."""
        pass

    @abstractmethod
    def rollback_transaction(self, tx_id: UUID) -> None:
        """Discards transaction modifications and restores original graph state."""
        pass
```

---

## 8. Data Models

```python
from dataclasses import dataclass, field
from typing import Dict, List, Tuple, Any, Optional
from uuid import UUID
from enum import Enum

class EntityType(Enum):
    OBJECT = "object"
    HUMAN = "human"
    ANIMAL = "animal"
    PLACE = "place"
    DEVICE = "device"
    APPLICATION = "application"
    FILE = "file"
    WINDOW = "window"
    PROCESS = "process"
    CONCEPT = "concept"
    IDEA = "idea"
    GOAL = "goal"
    RULE = "rule"

class RelationshipType(Enum):
    PARENT_OF = "parent_of"
    CHILD_OF = "child_of"
    CONTAINS = "contains"
    IS_NEAR = "is_near"
    IS_FAR = "is_far"
    FRIEND_OF = "friend_of"
    CREATOR_OF = "creator_of"
    OWNER_OF = "owner_of"
    USES = "uses"
    DEPENDS_ON = "depends_on"
    CONNECTED_TO = "connected_to"
    PART_OF = "part_of"
    CAUSES = "causes"
    EFFECT_OF = "effect_of"

@dataclass(frozen=True)
class SpatialState:
    coordinates: Tuple[float, float, float]
    bounding_box: Tuple[float, float, float, float, float, float]
    coordinate_frame: str
    velocity: Tuple[float, float, float] = (0.0, 0.0, 0.0)
    occlusion_level: float = 0.0

@dataclass(frozen=True)
class TemporalState:
    first_observed: float
    last_observed: float
    last_modified: float
    observation_count: int
    duration_active: float

@dataclass(frozen=True)
class BeliefState:
    confidence: float
    confidence_timeline: Tuple[float, ...]  # Chronological history, e.g. (0.41, 0.63, 0.82, 0.95)
    evidence_ids: Tuple[UUID, ...]
    is_contradictory: bool = False
    validation_status: str = "unverified"
    existence_state: str = "Observed"  # Tracks the object permanence belief lifecycle state

class RealityLayer(Enum):
    PHYSICAL_WORLD = "physical_world"  # Laptop, Phone, Table, Person
    DIGITAL_WORLD = "digital_world"    # Files, Windows, Browser Tabs, Emails
    INTERNAL_WORLD = "internal_world"  # Goals, Tasks, Conversations, Active Sessions

@dataclass(frozen=True)
class Entity:
    entity_id: UUID
    entity_type: EntityType
    reality_layer: RealityLayer
    canonical_name: str
    aliases: Tuple[str, ...]
    confidence: float
    created_at: float
    updated_at: float
    created_by: str  # Creator identity signature trace
    version: int
    class_label: str
    spatial: SpatialState
    temporal: TemporalState
    belief: BeliefState
    attributes: Dict[str, Any] = field(default_factory=dict)

@dataclass(frozen=True)
class Relationship:
    relationship_id: UUID
    source_id: UUID
    target_id: UUID
    relationship_type: RelationshipType
    confidence: float
    confidence_timeline: Tuple[float, ...]  # Chronological edge confidence timeline
    is_directed: bool = True
    created_at: float
    updated_at: float
    version: int  # Incrementing version of relationship state
    parent_relationship_id: Optional[UUID] = None  # Previous version UUID to maintain history
    attributes: Dict[str, Any] = field(default_factory=dict)

@dataclass(frozen=True)
class WorldVersion:
    version_id: int
    timestamp: float
    delta_id: UUID
    parent_version_id: Optional[int]

@dataclass(frozen=True)
class WorldSnapshot:
    snapshot_id: UUID
    version_id: int
    timestamp: float
    entities: Dict[UUID, Entity]
    relationships: Dict[UUID, Relationship]
    context_tags: Tuple[str, ...]

@dataclass(frozen=True)
class WorldDelta:
    delta_id: UUID
    version_id: int
    timestamp: float
    entities_added: Tuple[Entity, ...]
    entities_modified: Tuple[Entity, ...]
    entities_removed: Tuple[UUID, ...]
    relationships_added: Tuple[Relationship, ...]
    relationships_modified: Tuple[Relationship, ...]
    relationships_removed: Tuple[UUID, ...]
```

---

## 9. Entity System

### Taxonomy
Entities are categorized into Physical, Virtual, and Conceptual nodes to optimize routing.

```
                         ┌───────────────────────┐
                         │      World Node       │
                         └───────────┬───────────┘
                                     ▼
        ┌────────────────────────────┼───────────────────────────┐
        ▼                            ▼                           ▼
┌──────────────┐             ┌──────────────┐            ┌──────────────┐
│   Physical   │             │   Virtual    │            │  Conceptual  │
│ (Obj, Human, │             │ (App, File,  │            │(Goal, Rule,  │
│ Animal, Room)│             │ Window, Proc)│            │ Idea, Task)  │
└──────────────┘             └──────────────┘            └──────────────┘
```

### Lifecycle State Machine
```mermaid
state_diagram
    [*] --> Observed : Observation / Logic Ingestion
    Observed --> Confirmed : Multiple confirmations
    Confirmed --> Likely_Exists : Out of Sensory Range (Decay begins)
    Likely_Exists --> Temporarily_Missing : Prolonged unobservation
    Temporarily_Missing --> Inactive : Decay below 0.2
    Inactive --> Archived : Explicit archive command (Executive/Maintenance)
    Archived --> Observed : Re-observed / Sensor confirmation
    Inactive --> Observed : Re-observed
    Archived --> Deleted : Explicit removal only
    Inactive --> Deleted : Explicit removal only
```

### Identity and Ownership Rules
* **UUID Isolation:** Every resolved node must have a single UUID. It cannot be altered during context modifications.
* **Creator Trace Binding:** Entities created or modified by the user are permanently tagged with the `creator_signature` to prevent ownership confusion during multi-device synchronization.

---

## 10. Object System

### Object Properties
Objects are physical or virtual structures. Physical structures have mass, dimensions, material property attributes, and states. Virtual structures (like window contexts or clipboard buffers) have class classifications, text contents, process boundaries, and coordinates relative to device screens.

### State Representation
The World Model maps objects as a composite hierarchy of properties. If a laptop lid is closed, the part-whole hierarchy propagates the updated state down to the integrated screen component immediately.

---

## 11. Event System

### Event-Driven System Architecture
The World Model is event-driven. Polling the entire graph for state updates is prohibited due to compute bounds. When an update commits, the Event System publishes a `WorldEvent` to a thread-safe message bus.

```
       ┌────────────────────────┐
       │     Graph Mutation     │
       └───────────┬────────────┘
                   ▼
       ┌────────────────────────┐
       │      Event Bus         │
       └───────────┬────────────┘
                   ├────────────────────┬────────────────────┐
                   ▼                    ▼                    ▼
          ┌────────────────┐   ┌────────────────┐   ┌────────────────┐
          │   Attention    │   │   Executive    │   │ Long-Term Mem  │
          │ (Focus Adjust) │   │ (Interrupt Mgr)│   │ (Episode Write)│
          └────────────────┘   └────────────────┘   └────────────────┘
```

### Data Models & Enums
```python
class WorldEventType(Enum):
    ENTITY_CREATED = "entity_created"
    ENTITY_DECAYED = "entity_decayed"
    ENTITY_MUTATED = "entity_mutated"
    RELATIONSHIP_CHANGED = "relationship_changed"
    CONFLICT_RAISED = "conflict_raised"
    DEVICE_SYNC_RECEIVED = "device_sync_received"

@dataclass(frozen=True)
class WorldEvent:
    event_id: UUID
    event_type: WorldEventType
    timestamp: float
    target_id: UUID
    source_device_id: UUID
    delta: WorldDelta
```

---

## 12. Spatial Model

### Coordinates
Uses localized Cartesian coordinate mapping:
* **`relative_user`:** Centered on user head rotation anchors.
* **`global_room`:** Aligned to static environment markers.
* **`relative_device`:** Position coordinates on computer screens.

### Tracking and Occlusion
Linear trajectory mapping extrapolates locations of occluded physical targets. If an entity remains unobserved, its confidence decays over time.

### Multi-Factor Confidence Decay
Confidence decay is not merely time-based. To ensure high stability, the decay rate ($\lambda_{adjusted}$) is calculated dynamically against:
* **Sensor Trust:** Higher trust sensors slow down decay.
* **Recent Confirmations:** The higher the observation count, the slower the decay.
* **Identity Confidence:** Clean resolution matches slow down decay.
* **Cross-Body Observations:** Active confirmation by alternate body feeds slows down or halts decay.
Formula:
$$\lambda_{adjusted} = \frac{\lambda_{base}}{\text{Trust} \times \text{Confirmations} \times \text{Identity Confidence} \times \text{Cross-Body}}$$

---

## 13. Temporal Model & Versioning

### Temporal Graph representation
Maintains a sequential, linear history of world states. 

```
 Past                           Present (Active)                    Future
──────────────────────────────────────┼───────────────────────────────►
 [Version 250] ──► [Version 251] ──► [Version 252] ──► [Projected (Prediction)]
```

### World Versioning & Rollback Rules
1. **Incremental Versions:** Every write transaction commits an atomic delta and increments the global `version_id`.
2. **Version Log Ring Buffer:** Holds the last 1,000 versions in RAM.
3. **Rollback Execution:** The Executive can execute `rollback_to_version(version_id)`. The system retrieves the snapshot at the target version, flushes the active graph, and restores the selected state.

---

## 14. Context System

Aggregates multiple layers into a single search space:
* **User Context:** Active user metrics, posture, location.
* **Conversation Context:** Speakers, intent, current query.
* **Device Context:** Local active device registration mapping (capabilities, status).
* **Application Context:** Active processes, focused windows.
* **Task Context:** Current active goal path.

---

## 15. Belief System

### Confidence and Consensus
Evidence weights are aggregated using:
$$Confidence = 1.0 - \prod_{i \in Evidence} (1.0 - W_i)$$

### Truth Management
Conflicting multi-sensor updates trigger logical resolution rules. In the real world, observations are noisy. Therefore, conflict validation does not raise exceptions or abort transactions. If a conflict (such as conflicting observations of the same entity at different locations or circular containment loops) is detected, warning events are logged and confidences are adjusted via the `ConflictResolver`, allowing updates to proceed.

---

## 16. Knowledge Graph

Stores entities as nodes and relationships as edges. Indexes are built using local hash maps for ID indexing, spatial grids for proximity queries, and type indexes for taxonomical graph traversal.

---

## 17. Scene Integration

Perceived scenes from the Perception system are ingested by the ingestion pipeline. Scene builders convert raw coordinate bounding boxes and transcripts into structured observations, which are then passed to the Entity Resolver.

---

## 18. Executive Integration

The Executive queries the World Model to understand current reality before executing cycle decisions. During Stage 3 (Understanding) and Stage 5 (Prediction), the Executive pulls localized context snapshots to evaluate consequences.

---

## 19. Working Memory Integration

Active context entities are pushed to Working Memory focus workspaces. Working Memory coordinates focus biases, freezing the decay of actively processed nodes in the World Model.

---

## 20. Long-Term Memory Integration

Decayed nodes (Confidence $< 0.15$) are evicted from the active graph. The sync pipeline writes these nodes to LTM episodic tables and removes them from the active in-memory representation.

---

## 21. Prediction Interface

The Prediction system queries the World Model to obtain initial states. Projected predictions are matched against future incoming observations to update the prediction model weights.

---

## 22. Synchronization Pipeline

The Synchronization Pipeline ensures changes are propagated across the brain's internal systems (WM, LTM, Identity) and external client devices (mobile, laptop, robot). It manages update queues, versions, and conflict resolution over network connections.

---

## 23. Conflict Resolution

Rules resolving logical contradictions (e.g. conflicting observations of the same entity at distinct locations). Real-world noise is tolerated; validation checks log warnings and use the `ConflictResolver` to perform dynamic belief updates and confidence adjustments on the conflicting entities, rather than aborting the transaction.

### Multi-Object Unification Policy
When multiple identical objects exist in close proximity (e.g. 5 identical white cups in the kitchen), simple name or class matching is insufficient. The Entity Resolver must compute a unified Identity Score using:
$$\text{Identity Score} = \text{Identity Evidence} + \text{Appearance} + \text{Spatial History} + \text{Temporal History} + \text{Relationships} + \text{Sensor Metadata} + \text{Context}$$

---

## 24. Thread Safety & Transactions

### Transaction Manager
Updates to the world graph must go through the Transaction Manager to maintain consistency:

```python
class Transaction:
    def __init__(self, tx_id: UUID, graph: Any) -> None:
        self.tx_id = tx_id
        self.graph = graph
        self.original_states: Dict[UUID, Entity] = {}
        self.status = "ACTIVE"  # ACTIVE, COMMITTED, ROLLEDBACK

    def record_original_state(self, entity_id: UUID) -> None:
        if entity_id not in self.original_states and entity_id in self.graph.entities:
            self.original_states[entity_id] = self.graph.entities[entity_id]
```

### Mutex Locking Policies
1. **Re-entrant Reader-Writer Lock (RWLock):** Allows concurrent readers on queries, and exclusive write locking during transaction commits to prevent read-write race conditions.
2. **Atomic Commits:** A transaction must commit fully or rollback. If an update fails, all original states are restored from `original_states`.
3. **Timeout Rule:** Transactions must complete within 20ms or they are aborted to prevent blocking the cognitive cycle.

---

## 25. Performance Budget

### Read-Optimized Operations Principle
In the cognitive architecture, read queries occur orders of magnitude more frequently than world updates. Therefore, read operations must always be prioritized and optimized over write operations. This justifies the query cache design which bypasses graph traversal on repeated lookups.

### Resources Soft and Hard Limits
* **Active Graph Limit:** 2,000 nodes (Soft), 5,000 nodes (Hard).
* **Memory Limits:** Estimated memory usage depends on entity schema, relationship density, Python object overhead, and indexing strategy. Exact memory footprint at scale (e.g., 1,000,000 entities) must be validated through runtime profiling.
* **Ingestion Latency:** 5ms (Soft), 10ms (Hard).

### Algorithmic Complexity Budgets
To prevent the accidental introduction of inefficient algorithms during future extensions, all core operations are bound to strict time-complexity targets:

| Operation | Time Complexity Target |
| :--- | :---: |
| **Entity Lookup** | $O(1)$ |
| **Relationship Lookup** | $O(1) - O(\log N)$ |
| **Spatial Search** | $O(\log N)$ |
| **Context Lookup** | $O(1)$ |
| **Query Cache Hit** | $O(1)$ |
| **Transaction Commit** | $O(\log N)$ |

---

## 26. Verification

Verification is fully integrated into the existing Universe #1 Brain Production Verification Framework. Rather than using an isolated test run, all World Model tests are registered automatically under the unified runner:

```bash
python verification/freeze_validation.py
```

Under this framework, the following target test components are executed and validated:
* `world_graph_test` — Asserts spatial, temporal, and semantic store mutations.
* `entity_resolution_test` — Asserts de-duplication correctness and UUID consistency.
* `relationship_test` — Asserts edge versioning and parent relationship history.
* `belief_test` — Asserts confidence timeline accumulation.
* `query_engine_test` — Asserts planning steps, optimization, and query caching.
* `transaction_test` — Asserts write-lock isolation and thread safety.
* `rollback_test` — Asserts version-based graph rollbacks.
* `sync_test` — Asserts adherence to the fixed subsystem sync execution order.
* `world_model_e2e_test` — Asserts multi-device cognitive cycle integration.
* `world_model_stress_test` — Asserts performance budget and complexity thresholds under high node load.

---

## 27. CVS Compliance

The World Model complies with the **Cognitive Verification Standard (CVS)**. CVS tests verify memory footprints, epistemic boundary isolation, schema correctness, and relational invariants.

---

## 28. Freeze Criteria

The subsystem must pass 100% of the verification suite, meet all performance targets under stress testing, and have its API versions locked before it can be marked as frozen.

---

## 29. Multi-Device Cognitive Architecture

### Philosophy: Brain ≠ Body
The Universe #1 Brain is a centralized cognitive engine. Individual devices (Laptops, Smartwatches, Mobile Phones, Robots) are "bodies" or clients that host local sensor collections and display capabilities. The Brain remains single, continuous, and unified across all registered bodies.

```
                             ┌───────────────────┐
                             │    Cloud / Local  │
                             │    Unified Brain  │
                             └─────────▲─────────┘
                                       │
                ┌──────────────────────┼──────────────────────┐
                ▼                      ▼                      ▼
        ┌──────────────┐       ┌──────────────┐       ┌──────────────┐
        │  Laptop Body │       │  Mobile Body │       │  Robot Body  │
        └──────────────┘       └──────────────┘       └──────────────┘
```

### Device Registry & Session Manager
The World Model maintains an active registry of all devices authorized to access the shared cognitive state.

```python
@dataclass(frozen=True)
class DeviceRegistration:
    device_id: UUID
    device_name: str
    device_type: str  # "laptop", "mobile", "watch", "robot"
    capabilities: "BodyCapabilities"
    battery_level: float
    network_status: str  # "connected", "offline", "degraded"
    screen_size: Tuple[int, int]
    active_sensors: Tuple[str, ...]
    session_id: UUID
```

### Capability Manager
The Executive queries the Capability Manager to understand what actions the current device context can execute. The Brain does not target specific hardware APIs; it reads active capabilities:

```python
@dataclass(frozen=True)
class BodyCapabilities:
    has_camera: bool
    has_mic: bool
    has_gps: bool
    has_touch: bool
    has_keyboard: bool
    has_mouse: bool
    has_gpu: bool
    has_actuators: bool  # Can execute physical robotic movement
```

### Cross-Device Sync & Offline Queue
When a device is offline, it queues local updates in an **Offline Sync Queue**. When network connectivity is restored, the synchronization pipeline merges the updates:

```
 Offline State (Queue local updates) ──► Reconnection ──► Conflict Resolution ──► Merge Sync
```

1. **Vector Clocks:** Every update is stamped with a vector clock vector $[D_1: v_1, D_2: v_2, ...]$ to determine causal order.
2. **Conflict Resolution:** If a laptop and mobile phone submit contradictory updates to the same entity, the update from the primary active device (as determined by the session manager focus status) wins.
3. **Hybrid Brain Mode:** The system runs in a decentralized local mode (using local device compute) and syncs changes to the cloud/hybrid database when available.
