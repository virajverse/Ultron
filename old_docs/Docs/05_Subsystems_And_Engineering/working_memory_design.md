# Working Memory Engineering Design Specification (Version 1.0)

This document presents the complete Engineering Design for the **Working Memory System** of the Universe #1 Brain. It details a references-only, zero-ownership active workspace governed by configurable capacity limits, cycle-based decay, and thread-safe reentrant locks.

---

## 1. Working Memory Architecture

Working Memory serves as the central, short-lived active workspace for the Brain. It is a subsystem designed to store references to information needed for the *current cognitive cycle* only. 

### Core Components
1. **`WorkingMemorySystem` (Facade / Subsystem Shell):** Implements `IWorkingMemorySystem`. Serves as the coordination entry point, delegating queries and updates to specialized internal modules.
2. **`ReferenceRegistry` (Active Reference Workspace):** A registry that holds mapping records (`str` -> `ReferenceMetadata`). It stores references via `ReferenceHandle` structures, referencing nodes (observations, goals, active thoughts, etc.) located in other systems (World Model, Perception, etc.).
3. **`CapacityPolicyManager`:** Monitors memory boundaries and enforces limits dynamically based on a runtime-configurable policy.
4. **`DecayProcessor`:** Reduces the activation score and attention weight of registered references at the boundary of each cognitive cycle.

```mermaid
graph TD
    %% External System / Coordination
    Executive[Executive System] -->|1. update_state| WM[Working Memory Subsystem]
    Executive -->|2. get_state| WM

    %% Internal WM Composition
    subgraph Working Memory Subsystem
        WM --> Registry[ReferenceRegistry]
        WM --> PolicyMgr[CapacityPolicyManager]
        WM --> DecayProc[DecayProcessor]
    end

    %% Referencing Model
    Registry -->|holds abstract handles to| KGraph[(External Knowledge Nodes / World Model)]
    PolicyMgr -->|reads limits from| Config[CapacityPolicy Configuration]
```

### Integration and Alignment
- **Zero-Ownership Model:** Working Memory **owns no objects**. It stores no copies of knowledge nodes. It only holds abstract references (`ReferenceHandle` objects) mapping to their IDs. The actual node objects are owned by systems such as the World Model, Perception, and Long-Term Memory.
- **Abstraction Layer:** Working Memory has no direct coupling to the underlying graph's internal ID types (such as `UUID`). It relies on `ReferenceHandle` to wrap and abstract the identifiers.
- **Mind Synchronization:** At Stage 4 of the Canonical Cognitive Cycle, the Executive updates Working Memory with focused nodes. The Mind's `current_context` and active state are updated or verified against the active references in Working Memory.
- **Rule Compliance:** Separated strictly from Long-Term Memory (Rule 018), and does not make decisions (Rule 019).

---

## 2. Folder Structure

The implementation files will be organized as a clean package inside the `systems` directory:

```
e:\Taliyo Tech\VirajVerse\Brain_Mind\
└── systems\
    └── working_memory\
        ├── __init__.py          # Package entrypoint, exports WorkingMemorySystem
        ├── system.py            # WorkingMemorySystem (subsystem implementation)
        ├── registry.py          # ReferenceRegistry, ReferenceHandle, and ReferenceMetadata
        ├── policy.py            # CapacityPolicy & CapacityPolicyManager
        └── decay.py             # DecayProcessor (cycle-based decay logic)
```

---

## 3. Class Diagram

```mermaid
classDiagram
    class ICognitiveSystem {
        <<interface>>
        +name() : str*
        +initialize() : void*
    }

    class IWorkingMemorySystem {
        <<interface>>
        +get_state() : CognitiveState*
        +update_state(info: FocusedInformation) : void*
    }

    ICognitiveSystem <|-- IWorkingMemorySystem

    class WorkingMemorySystem {
        -name : str
        -registry : ReferenceRegistry
        -policy_manager : CapacityPolicyManager
        -decay_processor : DecayProcessor
        -lock : RLock
        -current_cycle_index : int
        +initialize() : void
        +get_state() : CognitiveState
        +update_state(info: FocusedInformation) : void
    }

    IWorkingMemorySystem <|.. WorkingMemorySystem

    class ReferenceHandle {
        +id : str
        +type : str
        +source : str
        +state : str
        +priority : float
    }

    class ReferenceMetadata {
        +handle : ReferenceHandle
        +activation_level : float
        +attention_weight : float
        +birth_cycle : int
        +last_accessed_cycle : int
        +is_locked : bool
        +boost_activation(amount: float) : void
        +set_attention_weight(weight: float) : void
        +decay(activation_decay: float, attention_decay: float) : void
    }

    class ReferenceRegistry {
        -references : Dict~str, ReferenceMetadata~
        +add_or_boost(handle: ReferenceHandle, cycle: int) : void
        +get_all() : List~ReferenceMetadata~
        +remove(handle_id: str) : void
        +clear() : void
        +touch(handle_id: str, cycle: int) : void
    }

    class CapacityPolicy {
        +max_total_references : int
        +type_limits : Dict~str, int~
        +decay_rate : float
        +attention_decay_rate : float
        +activation_threshold : float
    }

    class CapacityPolicyManager {
        +policy : CapacityPolicy
        +enforce_limits(registry: ReferenceRegistry) : void
        +validate_limit(type_name: str, count: int) : bool
    }

    class DecayProcessor {
        +apply_decay(registry: ReferenceRegistry, policy: CapacityPolicy) : void
    }

    WorkingMemorySystem *-- ReferenceRegistry
    WorkingMemorySystem *-- CapacityPolicyManager
    WorkingMemorySystem *-- DecayProcessor
    ReferenceRegistry *-- ReferenceMetadata
    ReferenceMetadata *-- ReferenceHandle
    CapacityPolicyManager *-- CapacityPolicy
```

---

## 4. State Model

The Working Memory references undergo state transitions based on focus, cycle progression, decay, and policy constraints.

### Reference Lifecycle State Machine

```mermaid
stateDiagram-v2
    [*] --> Unregistered : Cognitive Cycle Begins
    
    Unregistered --> Active : update_state() / registration
    note on left of Active
        activation_level = 1.0
        attention_weight = handle.priority
        birth_cycle = current_cycle
    end note

    Active --> Active : Referenced again / touch()
    note on right of Active
        activation_level boosted back to 1.0
        attention_weight reset to priority
        last_accessed_cycle updated
    end note

    Active --> Decaying : Cycle increment / end of cycle
    note on left of Decaying
        activation_level -= decay_rate
        attention_weight -= attention_decay_rate
    end note

    Decaying --> Active : Re-focused (attention selects reference)
    Decaying --> Decaying : Inactive cycle passes
    
    Decaying --> Pruned : activation_level < activation_threshold
    Decaying --> Evicted : capacity limit exceeded (lowest attention/activation evicted)
    
    Pruned --> [*] : Deleted from Registry
    Evicted --> [*] : Deleted from Registry
```

---

## 5. Data Models

These models will use Python's typing system and `dataclasses` (or simple structs) to ensure strong typing.

```python
from dataclasses import dataclass, field
from typing import Dict, Any, List
from uuid import UUID

@dataclass(frozen=True)
class ReferenceHandle:
    """
    Abstract handle pointing to a knowledge node in an external system.
    Decouples Working Memory from raw UUID schemas.
    """
    id: str           # Unique identifier string (UUID, URI, or distributed locator key)
    type: str         # Subclass type of KnowledgeNode (e.g. 'ObservationNode')
    source: str       # Originating system (e.g. 'perception', 'world_model')
    state: str        # State context flag (e.g. 'focused', 'cached', 'dormant')
    priority: float   # Priority weight of the node (0.0 to 1.0)


@dataclass
class ReferenceMetadata:
    """
    Metadata describing the state of an abstract reference held in Working Memory.
    Splits intrinsic activation strength from attentional weight.
    """
    handle: ReferenceHandle
    activation_level: float = 1.0      # Memory trace/recency strength (0.0 to 1.0)
    attention_weight: float = 1.0      # Attentional allocation focus (0.0 to 1.0)
    birth_cycle: int = 0
    last_accessed_cycle: int = 0
    is_locked: bool = False            # Protected references cannot be evicted

    def boost_activation(self, amount: float = 1.0) -> None:
        self.activation_level = min(1.0, self.activation_level + amount)

    def set_attention_weight(self, weight: float) -> None:
        self.attention_weight = max(0.0, min(1.0, weight))

    def decay(self, activation_decay: float, attention_decay: float) -> None:
        self.activation_level = max(0.0, self.activation_level - activation_decay)
        self.attention_weight = max(0.0, self.attention_weight - attention_decay)


@dataclass(frozen=True)
class CapacityPolicy:
    """
    Configuration policy defining limits and rates for Working Memory.
    """
    max_total_references: int = 2000
    type_limits: Dict[str, int] = field(default_factory=lambda: {
        "ObservationNode": 1000,
        "GoalNode": 50,
        "BeliefNode": 200,
        "PlanNode": 20,
        "RuleNode": 100,
        "TabReference": 100        # Web tabs mapping count
    })
    decay_rate: float = 0.1             # Activation decay rate per cycle
    attention_decay_rate: float = 0.15  # Attention decay rate per cycle
    activation_threshold: float = 0.15  # Minimum activation level before pruning
```

---

## 6. Public Interface

The public interface implements the frozen contract in `interfaces/system_interfaces.py`:

### `IWorkingMemorySystem` Specification

#### `get_state() -> CognitiveState`
* **Purpose:** Exposes active Working Memory references serialized inside the `context` dictionary.
* **Returns:** `CognitiveState` (complying with `models/cycle_models.py`). The `context` dictionary will have a strict layout:
  ```python
  {
      "active_cycle": int,
      "references": [
          {
              "handle": {
                  "id": str,
                  "type": str,
                  "source": str,
                  "state": str,
                  "priority": float
              },
              "activation_level": float,
              "attention_weight": float,
              "last_accessed_cycle": int
          },
          ...
      ]
  }
  ```

#### `update_state(info: FocusedInformation) -> None`
* **Purpose:** Updates active workspace references at Stage 4 using attention-focused nodes.
* **Behavior:** Maps incoming knowledge nodes into abstract `ReferenceHandle` instances. Registers new handles or boosts/updates existing metadata. Increments cycle index, decays activation/attention, and enforces capacity.
* **Inputs:** `FocusedInformation` containing a list of `KnowledgeNode` references.

---

## 7. Internal Interface

The internal structure consists of private methods to enforce constraints and safety:

- `_register_reference(handle: ReferenceHandle) -> None`
  Inserts a new `ReferenceMetadata` wrapping the `ReferenceHandle` into the registry.
- `_touch_reference(handle_id: str) -> None`
  Called on reference access. Re-boosts activation to `1.0` and updates `last_accessed_cycle`.
- `_apply_cycle_decay() -> None`
  Triggers the `DecayProcessor` to decrement `activation_level` and `attention_weight` on unlocked references.
- `_enforce_capacity_limits() -> None`
  Triggers the `CapacityPolicyManager` to prune references below the threshold and run the eviction policy.
- `_serialize_workspace() -> Dict[str, Any]`
  Serializes the current active registry metadata into a JSON-compatible dictionary for inclusion in `CognitiveState.context`.

---

## 8. Lifetime Rules

1. **Strict Cycle Dependence:** Lifespan is measured strictly in cognitive cycles. Wall-clock duration does not cause decay. Memory remains unchanged if no cycle is executed.
2. **Access Extension:** Touch events restore `activation_level` to `1.0` and reset the last accessed counter.
3. **Decay Lifespan:** A completely ignored reference has a lifespan of exactly:
   $$\text{Lifespan (cycles)} = \frac{1.0 - \text{activation\_threshold}}{\text{decay\_rate}}$$
   *Example:* With decay of `0.1` and threshold of `0.15`, an inactive reference will be pruned after $9$ cognitive cycles.

---

## 9. Capacity Rules

1. **Configurable Limits:** The `CapacityPolicy` is fully configurable at instantiation or runtime. No hard limits (like 7±2) are coded into logic.
2. **Type-Specific Isolation:** Limits for distinct types (e.g. observations vs goals) are isolated. Sensory spikes (e.g., 200 OCR boxes) will not displace active goals.
3. **Registry Enforcement:** Checked on every `update_state()` execution. If registry counts exceed type or total limits, the eviction policy is applied immediately.

---

## 10. Eviction Policy

When capacity limits are breached, references are evicted using the following structured priority:

### Eviction Priority Chain
1. **Filter Unlocked:** Locked references (e.g. active goals, or references explicitly marked `is_locked=True`) are excluded from eviction.
2. **Attention Weight Selection:** References are sorted ascending by `attention_weight` (lowest attention weight first).
3. **Activation Level Selection (Tie-breaker):** If attention weights are equal, sort ascending by `activation_level` (lowest activation level first).
4. **Recency Selection (Tie-breaker):** If activation levels are also equal, sort ascending by `last_accessed_cycle` (least recently accessed first).
5. **Eviction Execution:** The reference at the top of the sorted list is removed until the count matches the limit.

```python
# Eviction Selection Logic
candidates = [ref for ref in references if not ref.is_locked]
# Sort by attention first, then activation, then recency
candidates.sort(key=lambda r: (r.attention_weight, r.activation_level, r.last_accessed_cycle))

while len(current_references_of_type) > limit:
    evict_candidate = candidates.pop(0)
    registry.remove(evict_candidate.handle.id)
```

### Dependency-Aware Eviction (Design Note)
> [!IMPORTANT]
> **Dependency-Aware Eviction:** Future iterations of the eviction policy will check hierarchical dependencies. For example, if a parent plan is evicted, its step nodes must also be evicted to prevent orphaned references. References that have incoming active dependencies from other registered nodes should be protected or have their eviction priority boosted.

---

## 11. Read/Write Rules

1. **Read-Only Context:** Working Memory never mutates target objects. Other systems read Working Memory references by calling `get_state()` and resolving the `ReferenceHandle.id` to the actual knowledge nodes in their originating systems.
2. **Write-Through Cycle:** Writes occur exclusively via `update_state()`. The Executive or Attention system passes a list of active references. Working Memory maps them and increments activation.
3. **Origin Traceability (Provenance):** Traceability is preserved since the `ReferenceHandle` carries the originating `source` and the node's `id` information. The Executive can resolve this information in the World Model to trace its origin provenance, satisfying Rule 008 and Rule 009.

---

## 12. Thread Safety Strategy

During the Canonical Cognitive Cycle, parallel tasks are spawned (e.g., Long-Term Memory Retrieval and World Model Sync/Prediction running on helper threads). Thus, Working Memory must be thread-safe.

1. **Reentrant Lock (`threading.RLock`):** An `RLock` is used internally. It allows the thread currently holding the lock to re-acquire it without deadlocking (supporting nested helper calls or recursive cognitive operations in future phases).
2. **Lock Scope:** All public methods (`get_state`, `update_state`) and internal registry adjustments must execute within a `with self._lock:` block.
3. **Immutable Snapshots:** `get_state()` returns a snapshot containing a deep copy of the reference lists. This prevents concurrent modification exceptions if helper threads read the state while the main thread updates it.

```python
import threading

class WorkingMemorySystem(IWorkingMemorySystem):
    def __init__(self, policy: CapacityPolicy) -> None:
        self._lock = threading.RLock()
        # ... Other initialization
        
    def get_state(self) -> CognitiveState:
        with self._lock:
            # Return deep-copied snapshot of workspace state
            return CognitiveState(
                state=CognitiveStateEnum.THINKING,
                context=self._serialize_workspace()
            )
```

---

## 13. Canonical Execution Order

To align with human cognition and the Canonical Cognitive Cycle, the execution flow within `update_state` follows a strict deterministic order:

1. **Validate Structure:** Check that the input types and references are structurally sound (non-null IDs, non-empty types, valid source origins).
2. **Validate State:** Verify that all incoming state properties (such as importance score and priorities) are within boundaries [0.0, 1.0].
3. **Decay:** Apply cycle-based decay to existing unlocked references carried over from previous cycles, pruning those that fall below `activation_threshold`.
4. **Registry Registration / Touch-Boost:** Register new references at peak activation (`1.0`) and focus level, and reset touched reference attributes.
5. **Capacity Enforcement:** Enforce type-specific limits and total limits, executing eviction rules (sorting ascending by attention, activation, and recency) where necessary.
6. **Snapshot Preparation:** Create the JSON-serializable context representing the atomic state.
7. **Commit:** Ensure the state updates commit atomically; if any step in the sequence fails, the system rolls back to the prior clean state.

### Architectural Rationale
* **Previous-cycle references decay first:** Decaying prior traces at the start of a cycle represents the natural fading of past focus before a new cognitive step begins.
* **Newly introduced references begin with full activation:** By executing registry insertion after decay, fresh focus elements are guaranteed to enter the workspace with maximum activation (`1.0`) in their birth cycle.
* **No special-case skipping logic is required:** Running decay first naturally separates fading of old elements from registration of new elements, avoiding cycle-tracking variables or skip-decay flags inside `DecayProcessor`.
* **Registry remains passive:** The registry has no active prediction or learning tasks, matching its passive role under cognitive cycle boundaries.

---

## 14. Validation Plan

To verify that the Working Memory System complies with the Constitutions and Rules of the Universe #1 Brain:

| Rule ID | Rule Statement | Validation Check |
|---|---|---|
| **Rule 018** | Working Memory and Long-Term Memory must remain separate. | Verify that `WorkingMemorySystem` has no dependencies on, or imports from, `LongTermMemorySystem` or long-term storage mechanisms. |
| **Rule 019** | Memory does not make final decisions. | Verify that Working Memory exposes only state context (`CognitiveState`) and performs no evaluation, scoring, or candidate selection. |
| **Rule 020** | Learning updates memory. Memory never updates itself. | Ensure Working Memory does not autonomously spawn updates, learning, or feedback cycles. |
| **Rule 008** | Information must have a known origin. | Check that all registered `ReferenceHandle` structures hold the originating `source` mapping, keeping them traceable to their root provenance. |
| **Rule 029** | Cognitive systems have one defined responsibility. | Verify that Working Memory is only responsible for holding active cycle references. |

---

## 15. Unit Test Plan

A future suite of tests (e.g. `tests/test_working_memory.py`) will run using `pytest` to validate design specifications:

### Test Suite 1: Reference Registration and State Inspection
* **Test Case:** Test empty working memory state returns an empty list in `context["references"]`.
* **Test Case:** Test registering a node through `update_state` correctly translates it to a `ReferenceHandle` and adds its metadata with activation_level = `1.0` and attention_weight based on priority.
* **Test Case:** Test multiple calls to `update_state` with the same handle ID boosts the activation level back to `1.0` and sets attention_weight.

### Test Suite 2: Cycle-Based Decay
* **Test Case:** Test that calling `update_state` increments the internal cycle counter and decays unregistered nodes' activation_level and attention_weight by the policy rates.
* **Test Case:** Test that inactive nodes are automatically pruned when activation_level falls below the threshold.
* **Test Case:** Test that locked references (e.g., active goals) are exempt from decay pruning.

### Test Suite 3: Configurable Capacity and Eviction Policies
* **Test Case:** Test that setting a low capacity limit (e.g., max 3 items) evicts the reference with the lowest attention_weight (and activation_level as a tie-breaker).
* **Test Case:** Test type-specific limits: Sensory observations can be filled up to their distinct limit without evicting active goal references.
* **Test Case:** Test dynamic policy replacement at runtime updates capacity rules immediately.

### Test Suite 4: Thread Safety and Reentrancy
* **Test Case:** Test concurrent reads and writes from multiple threads do not raise race condition errors or state inconsistencies.
* **Test Case:** Test reentrancy: A single thread can execute nested operations that lock Working Memory multiple times without deadlocking.
* **Test Case:** Test that `get_state()` returns a snapshot copy that is not affected by concurrent additions.
