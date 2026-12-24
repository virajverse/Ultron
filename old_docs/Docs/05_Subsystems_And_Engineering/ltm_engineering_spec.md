# Long-Term Memory (LTM) Subsystem
## Phase 3 Engineering Specification (Version 1.2)

---

# Status

**Draft v1.2 — Proposed for Architectural Review**

---

## 1. Purpose

The Long-Term Memory (LTM) subsystem is the permanent, infinite-horizon knowledge repository of the Brain. It is responsible for the structured, persistent storage of the Brain’s experiences, concepts, skills, relationships, and identity parameters, as well as the associative retrieval of this information to support future cognitive cycles.

### 1.1 Core Responsibilities
* **Knowledge Preservation:** Storing valid knowledge nodes and relationships indefinitely.
* **Associative Retrieval:** Querying the persistent store and returning ranked records relevant to the current situational context.
* **Consolidation:** Migrating dynamic working references and short-term learned inputs into stable, long-term structures.
* **Forgetting Management:** Pruning or archiving information based on decay, validation, or resource-clearing policies.

### 1.2 Out of Scope (Explicit Non-Ownership)
* **Reasoning & Inference:** LTM does not infer new relationships or synthesize facts; it merely preserves and indexes them.
* **Decision Making & Value Evaluation:** LTM never selects actions or evaluates rewards.
* **Attention Allocation:** LTM does not determine what is currently relevant to focus on.
* **Language & Communication:** LTM stores semantic representations of language but does not generate linguistic sequences.
* **Direct Hardware/Sensor Access:** LTM is isolated from external systems and only interacts through the Executive.

---

## 2. Memory Taxonomy

To support a human-level cognitive architecture without structural overlap, the LTM subsystem partitions its responsibilities into eight specialized memory categories. Each category represents an independent authority over its partition.

```mermaid
graph TD
    LTM[Long-Term Memory Subsystem] --> Declarative[Declarative Division]
    LTM --> NonDeclarative[Non-Declarative Division]
    LTM --> Structural[Structural Division]

    Declarative --> Episodic[Episodic Memory]
    Declarative --> Semantic[Semantic Memory]
    Declarative --> Relationship[Relationship Memory]

    NonDeclarative --> Procedural[Procedural Memory]
    NonDeclarative --> Skill[Skill Memory]

    Structural --> Identity[Identity Memory]
    Structural --> GoalHistory[Goal History]
    Structural --> Emotional[Emotional Memory]
```

### 2.1 Episodic Memory
* **Ownership:** Owns the sequential record of experiences, events, and cognitive contexts over time.
* **Storage Rules:** Stored as an ordered sequence of events (`EventNode` arrays), indexed by timestamps, spatial contexts, and association keys.
* **Retrieval Rules:** Retrieved via temporal range searches, sequence traversal (next/previous event), or similarity searches matching event parameters.
* **Update Rules:** Append-only during consolidation. Historic episodic sequences are immutable.

### 2.2 Semantic Memory
* **Ownership:** Owns generalized, context-free factual knowledge, abstract concepts, and beliefs.
* **Storage Rules:** Stored as a directed graph where nodes represent concepts (`ConceptNode`) or beliefs (`BeliefNode`), and edges represent conceptual relations (`RelationNode`).
* **Retrieval Rules:** Retrieved via semantic similarity (vector distance matching) or graph traversal (n-hop neighbors).
* **Update Rules:** Updated via deduplication and consolidation. If a new belief contradicts an existing one, the truth model resolves it during index updates.

### 2.3 Procedural Memory
* **Ownership:** Owns step-by-step conditional scripts, action plans, and logic sequences.
* **Storage Rules:** Stored as hierarchical state machines or directed execution graphs (`PlanNode`), mapping situations to action patterns.
* **Retrieval Rules:** Queried using the target state objectives or matching current situational keys.
* **Update Rules:** Modified when learning feedback confirms a plan was suboptimal, updating the transitions or step indices.

### 2.4 Emotional Memory
* **Ownership:** Owns the emotional valence, risk weights, and cost/reward histories of nodes.
* **Storage Rules:** Stored as metadata associations (`TruthMetadata`, `ExperienceNode` valences) attached to episodic and semantic nodes.
* **Retrieval Rules:** Automatically loaded whenever their parent semantic or episodic nodes are retrieved.
* **Update Rules:** Updated via reinforcing learning delta feedback, modifying valences according to actual outcomes.

### 2.5 Identity Memory
* **Ownership:** Owns the permanent self-schema, core properties, and consistency thresholds of the `Self`.
* **Storage Rules:** Stored as a highly protected, singular self-state model containing the historical trace of self-manifestations.
* **Retrieval Rules:** Accessible only by the Identity System to verify self-continuity.
* **Update Rules:** Modified gradually during post-action consolidation; updates exceeding the stability limit ($>0.95$ confidence shift) are rejected.

### 2.6 Relationship Memory
* **Ownership:** Owns information about other agents, entities, and social networks.
* **Storage Rules:** Stored as social network subgraphs where nodes represent entities (`PersonNode`) and edges represent social relations.
* **Retrieval Rules:** Queried by person name, entity signature, or relationship type.
* **Update Rules:** Graph edge weights (trust, relation type) are updated dynamically during consolidation.

### 2.7 Skill Memory
* **Ownership:** Owns abstract execution routines, motor/cognitive skills, and parameter structures.
* **Storage Rules:** Stored as reusable macro packages (`SkillNode`) pointing to executable procedural sub-routines.
* **Retrieval Rules:** Queried by skill label or target action command.
* **Update Rules:** Modified only when a skill is refined or extended via learning feedback.

### 2.8 Goal History
* **Ownership:** Owns the log of past, active, and abandoned objectives.
* **Storage Rules:** Stored as a timeline of `GoalNode` entries, detailing start cycle, end cycle, priority trajectory, and success status.
* **Retrieval Rules:** Queried by goal status (e.g., active, completed, failed) or priority range.
* **Update Rules:** Append-only; goals can transition in status but their history is immutable.

---

## 3. Overall Architecture

The LTM subsystem is encapsulated within the `LongTermMemorySystem` class, exposing the `ILongTermMemorySystem` interface. It initializes internal category stores for structural organization, but both the Storage and Retrieval Pipelines bypass these stores, interacting directly with the physical database via the persistence engine adapter (`IPersistenceEngine`). The system operates under the absolute coordination of the `Executive`.

```mermaid
sequenceDiagram
    participant E as Executive
    participant LTM as LongTermMemorySystem
    participant CQ as ConsolidationQueue
    participant P as IPersistenceEngine
    participant I as Indexing Engine

    Note over E,LTM: Retrieval Flow (With Context)
    E->>LTM: retrieve(query_string, retrieval_context)
    LTM->>I: search_indexes(query_string, retrieval_context)
    I-->>LTM: match_ids
    LTM->>P: load_nodes(match_ids)
    P-->>LTM: node_objects
    LTM-->>E: MemoryResult(retrieved_nodes)

    Note over E,LTM: Storage Flow (Consolidation)
    E->>LTM: store(learning_result)
    LTM->>CQ: enqueue(learning_result.learned_nodes)
    LTM->>CQ: force_ready() & start_commit()
    CQ-->>LTM: pending_nodes
    LTM->>SP: process_write(pending_nodes)
    SP->>P: save_nodes(pending_nodes)
    SP->>I: update_indexes(pending_nodes)
    LTM-->>E: void (success)
```

### 3.1 Subsystem Boundaries
* **Encapsulation:** The internal databases, files, indexes, and partition classes are completely hidden from the rest of the Brain. No other subsystem can directly access LTM databases or files.
* **Dependency Flow:** LTM depends only on common interfaces and data models defined in `interfaces/` and `models/`. It has zero dependencies on concrete subsystems like `Perception`, `Attention`, or `Executive`.
* **Subsystem Isolation:** LTM never initiates calls to other subsystems. It operates strictly as a provider, responding only to requests from the `Executive`.

---

## 4. Folder Structure

The implementation files for the LTM subsystem will be structured under a dedicated package within the `systems` directory:

```
systems/
└── long_term_memory/
    ├── __init__.py                # Package initialization, exposing system class
    ├── system.py                  # Concrete LongTermMemorySystem implementation
    ├── exceptions.py              # LTM-specific exceptions (e.g. StorageError)
    ├── store/
    │   ├── base.py                # Abstract Base Store definition
    │   ├── episodic.py            # Episodic memory store
    │   ├── semantic.py            # Semantic memory store
    │   ├── procedural.py          # Procedural/Skill memory store
    │   └── identity_history.py    # Identity and Goal history store
    ├── pipeline/
    │   ├── storage.py             # Storage pipeline implementation
    │   ├── retrieval.py           # Retrieval pipeline implementation
    │   └── policy.py              # RetrievalRankingPolicy configuration
    ├── index/
    │   ├── vector_index.py        # Semantic vector similarity index
    │   ├── graph_index.py         # Graph relational index
    │   ├── temporal_index.py      # Timeline temporal index
    │   ├── keyword_index.py       # BM25 lexical keyword index
    │   ├── identity_index.py      # Self-schema mapping index
    │   └── goal_index.py          # Objective trajectory index
    ├── queue/
        └── consolidation_queue.py # Write buffer queue
```

---

## 5. Data Models

All LTM persistent data models inherit from the base `KnowledgeNode` defined in the frozen `models/knowledge_rep.py`. To ensure persistence compatibility and schema validation:

### 5.1 Serialized Node Structure
Every node saved to persistence is serialized as a JSON document containing:
```json
{
  "node_id": "UUID string",
  "node_type": "Class name (e.g., SemanticNode, GoalNode)",
  "timestamp": 1719602400.0,
  "version": 1,
  "origin": "Origin system tag",
  "importance_score": 0.85,
  "truth_metadata": {
    "source": "TruthSourceEnum value",
    "status": "TruthStatusEnum value",
    "confidence": 0.9
  },
  "properties": {
    "custom_attributes": "Depending on node type"
  }
}
```

### 5.2 Relation Persistence Schema
Relationships are persisted as directional links (`RelationNode` equivalents):
```json
{
  "relation_id": "UUID string",
  "source_id": "UUID string of source node",
  "target_id": "UUID string of target node",
  "relation_type": "Label describing the edge",
  "weight": 0.75
}
```

---

## 6. Public Interfaces

The public API of the LTM subsystem is defined by the `ILongTermMemorySystem` interface inside the frozen file `interfaces/system_interfaces.py`.

```python
class ILongTermMemorySystem(ICognitiveSystem):
    @abstractmethod
    def retrieve(self, query: str) -> MemoryResult:
        """
        Retrieves relevant long-term memory nodes based on the query string.
        Guarantees thread-safe, read-only search operations.
        """
        pass

    @abstractmethod
    def store(self, learning: LearningResult) -> None:
        """
        Stores newly learned nodes into persistent memory stores.
        Enforces atomic transaction boundaries and updates retrieval indexes.
        """
        pass
```

### 6.1 Memory Result Structure
The `MemoryResult` object returned by `retrieve()` exposes a flat list of retrieved nodes for the cycle:

It exposes:
1. **`retrieved_nodes: List[KnowledgeNode]`**: A list of retrieved `KnowledgeNode` objects.

This architecture guarantees that:
* The Executive can inspect the raw factual content of the retrieved memory snapshot directly.
* Callers receive copy snapshots to prevent mutating internal database states.

---

## 7. Internal Interfaces and Backend Abstractions

To coordinate internal partitions without exposing store implementations, and to decouple the LTM system from specific database vendors, all storage access is abstracted through core persistence interfaces.

### 7.1 `IPersistenceEngine`
The central storage adapter interface, decoupling node serialization and retrieval from the database:
```python
from abc import ABC, abstractmethod
from typing import List, Dict, Any
from uuid import UUID
from models.knowledge_rep import KnowledgeNode

class IPersistenceEngine(ABC):
    @abstractmethod
    def initialize_connection(self, config: Dict[str, Any]) -> None:
        """Sets up connection pools and schema constraints."""
        pass

    @abstractmethod
    def save_nodes(self, nodes: List[KnowledgeNode]) -> None:
        """Persists knowledge nodes atomically."""
        pass

    @abstractmethod
    def fetch_nodes(self, node_ids: List[UUID]) -> List[KnowledgeNode]:
        """Loads and reconstructs serialized nodes by their UUIDs."""
        pass

    @abstractmethod
    def delete_nodes(self, node_ids: List[UUID]) -> None:
        """Deletes nodes physically from the tables."""
        pass

    @abstractmethod
    def begin_transaction(self) -> None:
        """Starts an atomic transaction block."""
        pass

    @abstractmethod
    def commit_transaction(self) -> None:
        """Commits the active transaction."""
        pass

    @abstractmethod
    def rollback_transaction(self) -> None:
        """Aborts the transaction and rolls back changes."""
        pass
```

### 7.2 Database Provider Architecture
Concrete persistence engine adapters implement `IPersistenceEngine`, allowing simple plug-and-play swaps without code modifications in the storage stores:
* **`SQLitePersistence`**: Lightweight, single-file relational database adapter (default for local embedded setups).
* **`PostgresPersistence`**: Production-grade relational database adapter supporting concurrent connection pools and transactional isolation levels.
* **Future Extension Backends:**
  * **`GraphPersistenceEngine` (e.g. Neo4j):** Resolves relational structures and executes fast n-hop topological queries.
  * **`VectorPersistenceEngine` (e.g. Qdrant / Milvus):** Decouples dense embedding storage and nearest-neighbor search.

### 7.3 `IBaseStore`
Every memory category store is initialized with an `IPersistenceEngine` dependency:
```python
class IBaseStore(ABC):
    def __init__(self, persistence_engine: IPersistenceEngine) -> None:
        self.engine = persistence_engine

    @abstractmethod
    def write(self, nodes: List[KnowledgeNode]) -> None:
        pass

    @abstractmethod
    def read(self, node_ids: List[UUID]) -> List[KnowledgeNode]:
        pass

    @abstractmethod
    def delete(self, node_ids: List[UUID]) -> None:
        pass
```

### 7.4 `IMemoryIndex`
All indexing structures (graph, vector, spatial-temporal) implement this search interface:
```python
class IMemoryIndex(ABC):
    @abstractmethod
    def add(self, nodes: List[KnowledgeNode]) -> None:
        """Adds nodes to the index database."""
        pass

    @abstractmethod
    def query(self, query_vector: List[float], top_k: int) -> List[UUID]:
        """Returns the UUIDs of the top_k most similar nodes."""
        pass

    @abstractmethod
    def remove(self, node_ids: List[UUID]) -> None:
        """Removes nodes from the index."""
        pass
```

---

## 8. Storage Pipeline

The LTM Storage Pipeline processes incoming knowledge from `LearningResult` through seven sequential steps:

```
[LearningResult]
       │
       ▼
1. Validation (Verify schema, timestamp, origin constraints)
       │
       ▼
2. Classification (Inspect node types to route for proper indexing)
       │
       ▼
3. Deduplication (Check existing UUIDs or merge matching semantic text)
       │
       ▼
4. Versioning & Merge (Optimistic locking and revision updates)
       │
       ▼
5. Persistence (Commit nodes to physical storage engine via IPersistenceEngine)
       │
       ▼
6. Index Update (Insert coordinates into vector and graph indexes)
       │
       ▼
[Completed Write]
```

1. **Validation:** Asserts that every node has a valid UUID, timestamp, non-empty origin (Rule 008 compliance), and valid importance scores $[0.0, 1.0]$.
2. **Classification:** Inspects class types to apply type-specific index updates (e.g., `GoalNode` to Goal Index, `RelationNode` to graph index), bypassing individual store wrappers in favor of direct persistence engine execution.
3. **Deduplication:** Compares incoming nodes against active database records. If a matching semantic node exists (e.g. same concept label), they are prepared for the version merger.
4. **Versioning & Merge:** Integrates new data into existing records while preserving history (see Section 8.2).
5. **Persistence:** Executes bulk database write operations using the active `IPersistenceEngine`.
6. **Index Update:** Recalculates embeddings or relationship links and registers them in search indices.

### 8.1 Memory Consolidation Queue
To ensure cycle consistency and transaction atomicity, the LTM system implements an in-memory buffer called the **Consolidation Queue** which is flushed synchronously within the cognitive cycle:

```
Working Memory (Focused)
       │
       ▼
[LearningResult Generated by LearningSystem]
       │
       ▼
Consolidation Queue (Buffered in-memory queue)
       │
       ▼
Validation & Pipeline Processing (Synchronous flush inside store())
       │
       ▼
Long-Term Memory Persistence (IPersistenceEngine commit)
```

* **Enqueue Policy:** The Executive writes new memories by calling `store(learning_result)`. This inserts the elements directly into the `ConsolidationQueue`.
* **Synchronous Commit:** In the current phase, commits occur synchronously inside the cognitive cycle. Calling `store(learning_result)` immediately forces the queue to be ready and flushes the nodes through the Storage Pipeline, ensuring nodes stored in cycle $N$ are queryable in cycle $N+1$.

### 8.2 Memory Versioning Policy
When a new node update is stored, the LTM applies a strict version control policy:
* **Episodic Nodes:** Historically immutable. New occurrences are appended as new nodes with distinct timestamps; they are never merged.
* **Semantic, Skill, and Procedural Nodes:**
  * **Non-Contradictory Update:** If the attributes or context fields differ but do not violate truth status, the node's properties are merged. The version field is incremented ($v_{n+1} = v_n + 1$), and the `timestamp` is set to the current cycle.
  * **Contradictory Update:** If the new learning contradicts existing semantic truths, the old node's status is shifted to `CONTRADICTED`. The old node is archived but kept for historical context. A new node ($v_1$) is created and a directional `RelationNode` of type `SUPERSEDES` is written to link the new node to its predecessor.
* **Rollback:** Any write failure during a batch merge rolls back both the physical storage and the in-memory index updates to prevent version drift.

---

## 9. Retrieval Pipeline

The Retrieval Pipeline executes whenever the Executive queries LTM:

```
[Query String + Retrieval Context]
       │
       ▼
1. Query Understanding (Generate search query vectors and keywords)
       │
       ▼
2. Index Search (Parallel lookup across Vector, Graph, Temporal, Keyword, Identity, Goal indexes)
       │
       ▼
3. Ranking (Sort matches using RetrievalRankingPolicy configuration)
       │
       ▼
4. Confidence Evaluation (Filter matches below threshold)
       │
       ▼
[MemoryResult]
```

1. **Query Understanding:** Translates raw query text into lookup hashes, keyword tokens, or vector embeddings.
2. **Index Search:** Queries all index engines in parallel based on query structure.
3. **Ranking:** Sorts matched IDs using a multidimensional ranking formula guided by `RetrievalRankingPolicy`.
4. **Confidence Evaluation:** Filters out nodes whose Rank Score falls below a minimum confidence threshold ($0.15$).

### 9.1 Retrieval Context
Retrieval in the LTM is contextual. The Executive provides a structured **Retrieval Context Matrix** with every query. This context contains:
* **Current Goal:** Active goal IDs to boost goal-relevant memories.
* **Current Identity:** The active identity signature to filter memories consistent with the Self.
* **Current Attention:** High-priority nodes in the immediate attention window.
* **Working Memory State:** The IDs of nodes currently active in the workspace.
* **Current Emotional Valence:** Positive/negative valence vectors to bias retrieval towards emotionally congruent memories.
* **Current Time/Cycle Index:** Temporal indicators to boost recent or historically critical timeframes.

### 9.2 Retrieval Types
To match human memory access patterns, LTM provides eight distinct retrieval modalities:
* **Exact Retrieval:** Instantaneous point lookup of a specific node using its unique UUID key.
* **Semantic Retrieval:** Vector-based similarity search using cosine distance on text embeddings.
* **Temporal Retrieval:** Traversal of episodic event logs within specific cycle index ranges.
* **Graph Retrieval:** Navigation of the semantic graph via n-hop connection queries (e.g. finding related concepts).
* **Relationship Retrieval:** Relational search mapping social entities (`PersonNode`) and connection types.
* **Identity Retrieval:** Queries specific self-continuity parameters and historical trace signatures.
* **Goal Retrieval:** Retrieves goals filtered by priority, completion status, or success flags.
* **Hybrid Retrieval:** Multi-stage retrieval combining keyword BM25 lookup, vector similarity, and graph neighborhood expansion.

### 9.3 RetrievalRankingPolicy
To avoid hardcoded weight biases and allow the Executive (or attention mechanisms) to dynamically adapt retrieval properties based on state context, LTM introduces a runtime-configurable `RetrievalRankingPolicy`:

```python
from dataclasses import dataclass

@dataclass(frozen=True)
class RetrievalRankingPolicy:
    """
    Configuration policy defining coefficients for multidimensional retrieval ranking.
    Constraints: Sum of all weights must equal exactly 1.0. All weights >= 0.0.
    """
    semantic_weight: float = 0.25      # Cosine similarity weight (S_sim)
    recency_weight: float = 0.15       # Exponential recency decay weight (S_rec)
    importance_weight: float = 0.10    # Static importance index weight (S_imp)
    emotional_weight: float = 0.10     # Emotional congruence bias (S_emo)
    identity_weight: float = 0.10      # Self-schema overlap weight (S_id)
    goal_weight: float = 0.10          # Target goal proximity weight (S_goal)
    context_weight: float = 0.10       # Working memory context overlap (S_ctx)
    reliability_weight: float = 0.05   # Node source reliability score (S_rel)
    confidence_weight: float = 0.05    # Truth metadata confidence score (S_conf)

    def __post_init__(self) -> None:
        weights = [
            self.semantic_weight, self.recency_weight, self.importance_weight,
            self.emotional_weight, self.identity_weight, self.goal_weight,
            self.context_weight, self.reliability_weight, self.confidence_weight
        ]
        if any(w < 0.0 for w in weights):
            raise ValueError("All ranking weights must be non-negative.")
        if abs(sum(weights) - 1.0) > 1e-5:
            raise ValueError(f"Sum of ranking weights must equal exactly 1.0, got {sum(weights)}")
```

### 9.4 Multidimensional Retrieval Ranking Formula
The final rank score of a retrieved node is calculated using the active `RetrievalRankingPolicy` weights:

$$\text{Rank Score} = w_{\text{sim}} \cdot S_{\text{sim}} + w_{\text{rec}} \cdot S_{\text{rec}} + w_{\text{imp}} \cdot S_{\text{imp}} + w_{\text{emo}} \cdot S_{\text{emo}} + w_{\text{id}} \cdot S_{\text{id}} + w_{\text{goal}} \cdot S_{\text{goal}} + w_{\text{ctx}} \cdot S_{\text{ctx}} + w_{\text{rel}} \cdot S_{\text{rel}} + w_{\text{conf}} \cdot S_{\text{conf}}$$

Where:
* $S_{\text{sim}}$: Semantic similarity score (vector cosine similarity in $[-1.0, 1.0]$, normalized to $[0.0, 1.0]$).
* $S_{\text{rec}}$: Temporal recency score calculated using exponential decay: $e^{-\lambda \Delta t}$, where $\Delta t$ is the difference in cycle indices.
* $S_{\text{imp}}$: The node's baseline `importance_score` in $[0.0, 1.0]$.
* $S_{\text{emo}}$: Emotional congruence score matching the query's emotional valence vector with the node's emotional valence metadata.
* $S_{\text{id}}$: Identity relevance matching structural connections to the active self-state signature.
* $S_{\text{goal}}$: Path distance in the semantic graph between the node and the active goal nodes.
* $S_{\text{ctx}}$: Context overlap (percentage of shared reference IDs with active Working Memory).
* $S_{\text{rel}}$: Source reliability score based on the provenance rating of the node's origin.
* $S_{\text{conf}}$: Source confidence score from `TruthMetadata.confidence`.

---

## 10. Consolidation

Consolidation defines the rules of movement for knowledge from working/transient states into permanent structures. It does not perform learning itself.

### 10.1 Consolidation Authority Boundary
To preserve strict authority separation (complying with Rule 004):
* **Learning System:** Owns the **Generation Authority**. It compares prediction results with observed outcomes, conducts error analysis, and synthesizes the `LearningResult` containing learned nodes and discarded IDs.
* **Executive:** Owns the **Orchestration Authority**. It triggers the learning system, receives the output `LearningResult`, validates its parameters, and passes it to LTM.
* **Long-Term Memory:** Owns the **Persistence Authority**. It manages the queue buffers, executes versioning logic, writes records to disk, and updates indexing matrices.

---

## 11. Forgetting

LTM implements an active forgetting engine to maintain system efficiency and manage resource scaling.

### 11.1 Deletion
* **Rule:** Only occurs if a node is validated as completely corrupted, invalid, or explicitly deleted via a learning purge.
* **Effect:** Physical removal of the records from all database tables and search indexes.

### 11.2 Archival
* **Rule:** Applied to episodic nodes older than a specified duration threshold whose importance score is $< 0.3$.
* **Effect:** Serialized and compressed into cold-storage files. They are removed from fast memory indexes but can be loaded if explicitly targeted by historical queries.

### 11.3 Suppression
* **Rule:** Occurs when a node's activation decays below the critical threshold ($0.15$).
* **Effect:** The node remains in storage but is masked/hidden from vector search rankings, preventing it from appearing in standard associative retrievals.

---

## 12. Thread Safety

LTM must guarantee concurrent read operations (retrieval) while protecting write updates (storage).

### 12.1 Concurrency Rules
* **Reentrant Locks (`threading.RLock`):** A shared database lock is acquired during write transactions (`store`).
* **Reader-Writer Locks:** Multiple reader threads can execute `retrieve()` concurrently. If a write operation is requested, it blocks new reads, waits for active reads to complete, and updates the database exclusively.
* **Immutable Snapshot Returns:** `retrieve()` always returns deep copies of nodes wrapped inside `MemoryResult`. External systems cannot mutate the internal database state by altering returned objects.

---

## 13. Transactions

To prevent database fragmentation, LTM operates under strict ACID transactional boundaries.

### 13.1 Transaction Rules
* **Atomicity:** All node stores and index updates within a single `store(learning_result)` call must succeed or fail together.
* **Rollback Action:** If database write fails or index update raises an exception, the system rollback mechanism restores the database transaction log to the pre-call checkpoint, clearing all intermediate writes.
* **Index Sync Guarantee:** No index updates may commit until the physical database writes have successfully committed.

---

## 14. Validation Rules

Before committing any write operation to persistent storage, LTM validates compliance with the following constraints:

| Target | Parameter | Constraint | Error Raised |
| :--- | :--- | :--- | :--- |
| `KnowledgeNode` | `node_id` | Must be a valid UUID v4 | `ValidationError` |
| `KnowledgeNode` | `origin` | Must be a non-empty string | `ValidationError` |
| `KnowledgeNode` | `importance_score` | Must be in range $[0.0, 1.0]$ | `ValidationError` |
| `TruthMetadata` | `confidence` | Must be in range $[0.0, 1.0]$ | `ValidationError` |
| `GoalNode` | `priority` | Must be in range $[0.0, 1.0]$ | `ValidationError` |

---

## 15. Failure Recovery

To ensure long-term data integrity:

### 15.1 Recovery Procedures
* **Write-Ahead Logging (WAL):** All write actions are recorded in a transaction log file before execution. If the system crashes mid-write, the database re-applies the log on reboot.
* **Index Rebuilding:** If vector index search returns a missing node ID, LTM raises a non-fatal `IndexOutofSyncError`. A background thread rebuilds the vector index database from the raw node persistence store.

---

## 16. Memory Index Authority

To guarantee fast search performance across diverse modalities, the LTM subsystem partitions index tracking into six dedicated index managers. Each index engine maintains a mapping between search keys and physical node IDs:

* **Vector Index Engine:** Stores semantic embeddings of Concept, Belief, and Event nodes, executing fast cosine distance nearest-neighbor queries.
* **Graph Index Engine:** Maintains relational matrices mapping directional source/target node linkages (`RelationNode`).
* **Temporal Index Engine:** Organizes episodic occurrences chronologically, supporting cycle-based interval queries.
* **Keyword Index Engine:** A BM25 lexical scanner indexing node text properties, allowing exact matches and token-based substring lookups.
* **Identity Index Engine:** Tracks identity continuity signatures, mapping past SelfStates and verification hashes.
* **Goal Index Engine:** Tracks goal status timelines and priority histories, optimizing goal path searches.

---

## 17. The Complete Memory Lifecycle

The end-to-end trace of a memory trace's lifecycle stages is defined below:

```
[Reality Signals]
       │
       ▼
1. Observe (Perception parses sensory signals into representations)
       │
       ▼
2. Working Memory (Focused information becomes active reference handles)
       │
       ▼
3. Consolidation Queue (Learned nodes buffered in write queue)
       │
       ▼
4. Validation (Structural schema and value constraints verified)
       │
       ▼
5. Classification (Assigned to episodic, semantic, procedural, etc. stores)
       │
       ▼
6. Deduplication (Incoming records merged or versioned with existing entries)
       │
       ▼
7. Persistence (Committed to physical storage engine via IPersistenceEngine)
       │
       ▼
8. Indexing (Registered in Vector, Graph, Temporal, Keyword, Identity, Goal indexes)
       │
       ▼
9. Retrieval (Executive queries indexes using multi-dimensional context and RetrievalRankingPolicy)
       │
       ▼
10. Reactivation (Retrieved nodes injected back into Working Memory workspace)
       │
       ▼
11. Learning (Action outcomes compared with prediction results)
       │
       ▼
12. Update (Subsequent learning reinforces or contradicts memory properties)
       │
       ▼
13. Archival (Cold storage compression of low-activation nodes)
       │
       ▼
14. Forget (Permanent suppression or physical deletion of faded nodes)
```

---

## 18. Integration

LTM interacts exclusively with the Executive. It maintains strict isolation boundaries:

* **Executive as Coordinator:** The Executive calls `LTM.retrieve` during Stage 5 of the cycle, and `LTM.store` during Stage 14.
* **Working Memory Isolation:** LTM never reads from or writes to Working Memory. They are completely separated (complying with Rule 018). Working Memory references are passed into LTM only via `LearningResult` managed by the Executive.

---

## 19. Unit Test Strategy

To verify the Long-Term Memory implementation, a complete suite of unit and integration tests must validate the following requirements:

### 19.1 Storage Pipeline Tests
* **Test Node Validation:** Assert `ValidationError` is raised if a node lacks an origin or has out-of-bound values.
* **Test Transaction Rollback:** Verify that if an index update fails during `store()`, no records are written to persistence.
* **Test Semantic Deduplication:** Verify that writing a semantic node with duplicate data merges properties and increments versions.

### 19.2 Retrieval Pipeline Tests
* **Test Similarity Search:** Verify that querying with a semantic string returns nodes matching vector similarity.
* **Test Confidence Filter:** Assert that nodes with similarity scores below $0.15$ are filtered out.
* **Test Dynamic Policy Weighting:** Verify that changing weights in `RetrievalRankingPolicy` alters the ranking order of retrieved nodes.

### 19.3 Concurrency Tests
* **Test Concurrent Read/Write:** Verify that calling `store` while multiple `retrieve` calls are active is thread-safe and does not corrupt data.

---

## 20. Freeze Criteria

The Long-Term Memory subsystem can be marked as frozen only when:
1. **Interface Compliance:** The subsystem implements the complete `ILongTermMemorySystem` interface.
2. **ACID Verification:** Unit tests prove transactional rollback functionality works under write failures.
3. **100% Test Pass Rate:** All LTM-specific unit tests pass successfully.
4. **Zero Memory Leaks:** Memory usage remains stable across 10,000 simulated storage/retrieval cycles.
5. **Decoupled Backend Verification:** Persistence tests succeed on both SQLite and mock database drivers using `IPersistenceEngine`.
