# Slice `s13_systems_working_memory_world_model` — Working Memory + World Model

**Files in slice:** 43 | **Lines:** 3249 | **Verified edges:** 309 | **Dead callables:** 66

**Canon anchor:** Laws 3, 6, 9, 12 (single coherent World, present focus) — `01 §3; 02 §3.3 working focus`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/working_memory/__init__.py` | 28 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/working_memory/decay.py` | 24 | 1 | 0 | 2 | 2 | 0 | AST_FULL_SCAN |
| 3 | `systems/working_memory/exceptions.py` | 33 | 8 | 0 | 0 | 42 | 0 | AST_FULL_SCAN |
| 4 | `systems/working_memory/policy.py` | 123 | 2 | 0 | 12 | 8 | 0 | AST_FULL_SCAN |
| 5 | `systems/working_memory/registry.py` | 170 | 3 | 0 | 18 | 19 | 0 | AST_FULL_SCAN |
| 6 | `systems/working_memory/system.py` | 353 | 1 | 0 | 45 | 9 | 7 | AST_FULL_SCAN |
| 7 | `systems/world_model/__init__.py` | 7 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 8 | `systems/world_model/context/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 9 | `systems/world_model/context/device_context.py` | 41 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 10 | `systems/world_model/context/manager.py` | 35 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 11 | `systems/world_model/exceptions.py` | 11 | 3 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 12 | `systems/world_model/graph/belief.py` | 51 | 1 | 0 | 1 | 9 | 0 | AST_FULL_SCAN |
| 13 | `systems/world_model/graph/core_graph.py` | 197 | 1 | 0 | 89 | 17 | 0 | AST_FULL_SCAN |
| 14 | `systems/world_model/graph/entity_store.py` | 42 | 1 | 0 | 0 | 11 | 0 | AST_FULL_SCAN |
| 15 | `systems/world_model/graph/graph_lock.py` | 50 | 1 | 0 | 0 | 24 | 0 | AST_FULL_SCAN |
| 16 | `systems/world_model/graph/indexes/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 17 | `systems/world_model/graph/indexes/context_index.py` | 33 | 1 | 0 | 0 | 8 | 0 | AST_FULL_SCAN |
| 18 | `systems/world_model/graph/indexes/entity_index.py` | 48 | 1 | 0 | 0 | 7 | 0 | AST_FULL_SCAN |
| 19 | `systems/world_model/graph/indexes/relationship_index.py` | 24 | 1 | 0 | 0 | 7 | 0 | AST_FULL_SCAN |
| 20 | `systems/world_model/graph/indexes/spatial_index.py` | 60 | 1 | 0 | 4 | 12 | 0 | AST_FULL_SCAN |
| 21 | `systems/world_model/graph/indexes/temporal_index.py` | 51 | 1 | 0 | 2 | 10 | 0 | AST_FULL_SCAN |
| 22 | `systems/world_model/graph/relationship_store.py` | 105 | 1 | 0 | 2 | 16 | 0 | AST_FULL_SCAN |
| 23 | `systems/world_model/graph/spatial.py` | 70 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 24 | `systems/world_model/graph/temporal.py` | 41 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 25 | `systems/world_model/hooks_registry.py` | 28 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 26 | `systems/world_model/pipeline/conflict/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 27 | `systems/world_model/pipeline/conflict/confidence.py` | 24 | 1 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 28 | `systems/world_model/pipeline/conflict/resolver.py` | 45 | 1 | 0 | 3 | 1 | 0 | AST_FULL_SCAN |
| 29 | `systems/world_model/pipeline/conflict/rule_engine.py` | 70 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 30 | `systems/world_model/pipeline/delta_pipeline.py` | 175 | 1 | 0 | 11 | 6 | 0 | AST_FULL_SCAN |
| 31 | `systems/world_model/pipeline/ingestion.py` | 95 | 1 | 0 | 4 | 1 | 4 | AST_FULL_SCAN |
| 32 | `systems/world_model/pipeline/resolution.py` | 141 | 1 | 1 | 6 | 3 | 0 | AST_FULL_SCAN |
| 33 | `systems/world_model/pipeline/sync.py` | 4 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 34 | `systems/world_model/pipeline/transactions/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 35 | `systems/world_model/pipeline/transactions/rollback.py` | 26 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 36 | `systems/world_model/pipeline/transactions/transaction_manager.py` | 144 | 1 | 0 | 1 | 3 | 3 | AST_FULL_SCAN |
| 37 | `systems/world_model/pipeline/transactions/version_manager.py` | 38 | 1 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 38 | `systems/world_model/query/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 39 | `systems/world_model/query/cache.py` | 134 | 1 | 0 | 5 | 18 | 0 | AST_FULL_SCAN |
| 40 | `systems/world_model/query/executor.py` | 85 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 41 | `systems/world_model/query/optimizer.py` | 35 | 2 | 0 | 1 | 3 | 0 | AST_FULL_SCAN |
| 42 | `systems/world_model/query/planner.py` | 61 | 2 | 0 | 1 | 3 | 0 | AST_FULL_SCAN |
| 43 | `systems/world_model/system.py` | 542 | 1 | 0 | 98 | 24 | 26 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_MEMORY_STORES -.-> nSG_COGNITION
```


---

## `systems/working_memory/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/working_memory/__init__.py:1-28` (verified length 28 lines, 821 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/working_memory/decay.py`

### Q1. WHAT IS IT?

- Path: `systems/working_memory/decay.py:1-24` (verified length 24 lines, 1027 bytes).
- Classes: `DecayProcessor` L4-24 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/working_memory/system.py` x2 (e.g. `DecayProcessor`).

Outgoing callees/channels: `CALL ReferenceRegistry._get_mutable_all` x1; `CALL ReferenceRegistry.remove` x1.

Evidence lines: `systems/working_memory/decay.py:11 -> systems/working_memory/registry.py:ReferenceRegistry._get_mutable_all`, `systems/working_memory/decay.py:24 -> systems/working_memory/registry.py:ReferenceRegistry.remove`.

```mermaid
flowchart LR
  nDecayProcessor["DecayProcessor (L4-24)"]
  nDecayProcessor_apply_decay -->|"_get_mutable_all"| t_nReferenceRegistryReferenceRegistry__get_mutable_all["ReferenceRegistry._get_mutable_all @systems/working_memory/registry.py"]
  nDecayProcessor_apply_decay -->|"remove"| t_nReferenceRegistryReferenceRegistry_remove["ReferenceRegistry.remove @systems/working_memory/registry.py"]
  i_nWorkingMemorySystem___init__systems_working_memory_system_py["WorkingMemorySystem.__init__"] --> nsystems_working_memory_decay_py
  i_nWorkingMemorySystem_update_statesystems_working_memory_syste["WorkingMemorySystem.update_state"] --> nsystems_working_memory_decay_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecayProcessor.apply_decay` L11 -> `ReferenceRegistry._get_mutable_all` [CALL/LIVE_WIRED]
1. `DecayProcessor.apply_decay` L24 -> `ReferenceRegistry.remove` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Reduces the activation score and attention weight of registered references  at the boundary of each cognitive cycle, pruning below-threshold references.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/working_memory/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/working_memory/exceptions.py:1-33` (verified length 33 lines, 1125 bytes).
- Classes: `WorkingMemoryError` L1-3 (bases: Exception, 0 methods); `InvalidReferenceError` L5-7 (bases: WorkingMemoryError, 0 methods); `DuplicateReferenceError` L9-11 (bases: WorkingMemoryError, 0 methods); `CapacityExceededError` L13-15 (bases: WorkingMemoryError, 0 methods); `LockedReferenceError` L17-19 (bases: WorkingMemoryError, 0 methods); `SnapshotConsistencyError` L21-23 (bases: WorkingMemoryError, 0 methods); `InvalidReferenceStateError` L25-27 (bases: WorkingMemoryError, 0 methods); `SubsystemNotReadyError` L30-32 (bases: WorkingMemoryError, 0 methods).
- Owned state: module-level definitions only (8 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 42, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/working_memory/registry.py` x18 (e.g. `InvalidReferenceError`); `systems/working_memory/system.py` x17 (e.g. `SubsystemNotReadyError`); `systems/working_memory/policy.py` x7 (e.g. `InvalidReferenceStateError`).

```mermaid
flowchart LR
  nWorkingMemoryError["WorkingMemoryError (L1-3)"]
  nInvalidReferenceError["InvalidReferenceError (L5-7)"]
  nDuplicateReferenceError["DuplicateReferenceError (L9-11)"]
  nCapacityExceededError["CapacityExceededError (L13-15)"]
  nLockedReferenceError["LockedReferenceError (L17-19)"]
  nSnapshotConsistencyError["SnapshotConsistencyError (L21-23)"]
  nInvalidReferenceStateError["InvalidReferenceStateError (L25-27)"]
  nSubsystemNotReadyError["SubsystemNotReadyError (L30-32)"]
  i_nCapacityPolicy___post_init__systems_working_memory_policy_py["CapacityPolicy.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nCapacityPolicy___post_init__systems_working_memory_policy_py["CapacityPolicy.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nCapacityPolicy___post_init__systems_working_memory_policy_py["CapacityPolicy.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nCapacityPolicy___post_init__systems_working_memory_policy_py["CapacityPolicy.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nCapacityPolicy___post_init__systems_working_memory_policy_py["CapacityPolicy.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nCapacityPolicyManager_enforce_limitssystems_working_memory_p["CapacityPolicyManager.enforce_limits"] --> nsystems_working_memory_exceptions_py
  i_nCapacityPolicyManager_enforce_limitssystems_working_memory_p["CapacityPolicyManager.enforce_limits"] --> nsystems_working_memory_exceptions_py
  i_nReferenceHandle___post_init__systems_working_memory_registry["ReferenceHandle.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nReferenceHandle___post_init__systems_working_memory_registry["ReferenceHandle.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nReferenceHandle___post_init__systems_working_memory_registry["ReferenceHandle.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nReferenceHandle___post_init__systems_working_memory_registry["ReferenceHandle.__post_init__"] --> nsystems_working_memory_exceptions_py
  i_nReferenceHandle___post_init__systems_working_memory_registry["ReferenceHandle.__post_init__"] --> nsystems_working_memory_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Working Memory system errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 42 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/working_memory/policy.py`

### Q1. WHAT IS IT?

- Path: `systems/working_memory/policy.py:1-123` (verified length 123 lines, 5326 bytes).
- Classes: `CapacityPolicy` L10-53 (bases: object, 2 methods); `CapacityPolicyManager` L56-122 (bases: object, 4 methods).
- Owned state: instance attributes `CapacityPolicyManager.policy` L61, `CapacityPolicyManager.locked_skip_count` L62, `CapacityPolicyManager.eviction_count` L63
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/working_memory/system.py` x5 (e.g. `CapacityPolicyManager.__init__`); `systems/brain_builder.py` x1 (e.g. `CapacityPolicy`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `CapacityPolicy`); `systems/working_memory/policy.py` x1 (e.g. `CapacityPolicy.evolve`).

Outgoing callees/channels: `CALL InvalidReferenceStateError` x5; `CALL ReferenceRegistry.get_all` x2; `CALL CapacityExceededError` x2; `CALL ReferenceRegistry.remove` x2; `CALL CapacityPolicy.evolve` x1.

Evidence lines: `systems/working_memory/policy.py:32 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/policy.py:34 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/policy.py:36 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/policy.py:38 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/policy.py:41 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/policy.py:71 -> systems/working_memory/policy.py:CapacityPolicy.evolve`, `systems/working_memory/policy.py:75 -> systems/working_memory/registry.py:ReferenceRegistry.get_all`, `systems/working_memory/policy.py:95 -> systems/working_memory/exceptions.py:CapacityExceededError`.

```mermaid
flowchart LR
  nCapacityPolicy["CapacityPolicy (L10-53)"]
  nCapacityPolicyManager["CapacityPolicyManager (L56-122)"]
  nCapacityPolicy___post_init__ -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nCapacityPolicyManager_adapt_policy -->|"evolve"| t_nCapacityPolicyCapacityPolicy_evolve["CapacityPolicy.evolve @systems/working_memory/policy.py"]
  nCapacityPolicyManager_enforce_limits -->|"get_all"| t_nReferenceRegistryReferenceRegistry_get_all["ReferenceRegistry.get_all @systems/working_memory/registry.py"]
  nCapacityPolicyManager_enforce_limits -->|"CapacityExceededError"| t_nCapacityExceededErrorCapacityExceededError["CapacityExceededError @systems/working_memory/exceptions.py"]
  nCapacityPolicyManager_enforce_limits -->|"remove"| t_nReferenceRegistryReferenceRegistry_remove["ReferenceRegistry.remove @systems/working_memory/registry.py"]
  i_nSubsystemResolver_get_working_memory_systemsystems_brain_bui["SubsystemResolver.get_working_memory_system"] --> nsystems_working_memory_policy_py
  i_nSubsystemResolver_get_working_memory_systemsystems_language_["SubsystemResolver.get_working_memory_system"] --> nsystems_working_memory_policy_py
  i_nCapacityPolicyManager_adapt_policysystems_working_memory_pol["CapacityPolicyManager.adapt_policy"] --> nsystems_working_memory_policy_py
  i_nWorkingMemorySystem___init__systems_working_memory_system_py["WorkingMemorySystem.__init__"] --> nsystems_working_memory_policy_py
  i_nWorkingMemorySystem___init__systems_working_memory_system_py["WorkingMemorySystem.__init__"] --> nsystems_working_memory_policy_py
  i_nWorkingMemorySystem___init__systems_working_memory_system_py["WorkingMemorySystem.__init__"] --> nsystems_working_memory_policy_py
  i_nWorkingMemorySystem_adapt_policysystems_working_memory_syste["WorkingMemorySystem.adapt_policy"] --> nsystems_working_memory_policy_py
  i_nWorkingMemorySystem_update_statesystems_working_memory_syste["WorkingMemorySystem.update_state"] --> nsystems_working_memory_policy_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CapacityPolicy.__post_init__` L32 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `CapacityPolicy.__post_init__` L34 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `CapacityPolicy.__post_init__` L36 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `CapacityPolicy.__post_init__` L38 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `CapacityPolicy.__post_init__` L41 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.adapt_policy` L71 -> `CapacityPolicy.evolve` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.enforce_limits` L75 -> `ReferenceRegistry.get_all` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.enforce_limits` L95 -> `CapacityExceededError` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.enforce_limits` L100 -> `ReferenceRegistry.remove` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.enforce_limits` L105 -> `ReferenceRegistry.get_all` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.enforce_limits` L115 -> `CapacityExceededError` [CALL/LIVE_WIRED]
1. `CapacityPolicyManager.enforce_limits` L120 -> `ReferenceRegistry.remove` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Configuration policy defining limits and rates for Working Memory.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 12 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CapacityPolicyManager.update_policy` L65.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/working_memory/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/working_memory/registry.py:1-170` (verified length 170 lines, 7895 bytes).
- Classes: `ReferenceHandle` L11-35 (bases: object, 1 methods); `ReferenceMetadata` L39-84 (bases: object, 4 methods); `ReferenceRegistry` L87-169 (bases: object, 8 methods).
- Owned state: instance attributes `ReferenceMetadata.activation_level` L73, `ReferenceMetadata.attention_weight` L78, `ReferenceRegistry.references` L93
- Concurrency evidence: none detected
- In-edges: 19, out-edges: 18.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/working_memory/system.py` x13 (e.g. `ReferenceRegistry.__init__`); `systems/working_memory/policy.py` x4 (e.g. `ReferenceRegistry.get_all`); `systems/working_memory/decay.py` x2 (e.g. `ReferenceRegistry._get_mutable_all`).

Outgoing callees/channels: `CALL InvalidReferenceStateError` x10; `CALL InvalidReferenceError` x6; `CALL DuplicateReferenceError` x1; `CALL LockedReferenceError` x1.

Evidence lines: `systems/working_memory/registry.py:25 -> systems/working_memory/exceptions.py:InvalidReferenceError`, `systems/working_memory/registry.py:27 -> systems/working_memory/exceptions.py:InvalidReferenceError`, `systems/working_memory/registry.py:29 -> systems/working_memory/exceptions.py:InvalidReferenceError`, `systems/working_memory/registry.py:31 -> systems/working_memory/exceptions.py:InvalidReferenceError`, `systems/working_memory/registry.py:35 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/registry.py:54 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/registry.py:58 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`, `systems/working_memory/registry.py:62 -> systems/working_memory/exceptions.py:InvalidReferenceStateError`.

```mermaid
flowchart LR
  nReferenceHandle["ReferenceHandle (L11-35)"]
  nReferenceMetadata["ReferenceMetadata (L39-84)"]
  nReferenceRegistry["ReferenceRegistry (L87-169)"]
  nReferenceHandle___post_init__ -->|"InvalidReferenceError"| t_nInvalidReferenceErrorInvalidReferenceError["InvalidReferenceError @systems/working_memory/exceptions.py"]
  nReferenceHandle___post_init__ -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceMetadata___post_init__ -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceMetadata_boost_activation -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceMetadata_set_attention_weight -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceMetadata_decay -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceRegistry_add_or_boost -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceRegistry_add_or_boost -->|"DuplicateReferenceError"| t_nDuplicateReferenceErrorDuplicateReferenceError["DuplicateReferenceError @systems/working_memory/exceptions.py"]
  nReferenceRegistry_remove -->|"InvalidReferenceError"| t_nInvalidReferenceErrorInvalidReferenceError["InvalidReferenceError @systems/working_memory/exceptions.py"]
  nReferenceRegistry_remove -->|"LockedReferenceError"| t_nLockedReferenceErrorLockedReferenceError["LockedReferenceError @systems/working_memory/exceptions.py"]
  nReferenceRegistry_touch -->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nReferenceRegistry_touch -->|"InvalidReferenceError"| t_nInvalidReferenceErrorInvalidReferenceError["InvalidReferenceError @systems/working_memory/exceptions.py"]
  i_nDecayProcessor_apply_decaysystems_working_memory_decay_py_11["DecayProcessor.apply_decay"] --> nsystems_working_memory_registry_py
  i_nDecayProcessor_apply_decaysystems_working_memory_decay_py_24["DecayProcessor.apply_decay"] --> nsystems_working_memory_registry_py
  i_nCapacityPolicyManager_enforce_limitssystems_working_memory_p["CapacityPolicyManager.enforce_limits"] --> nsystems_working_memory_registry_py
  i_nCapacityPolicyManager_enforce_limitssystems_working_memory_p["CapacityPolicyManager.enforce_limits"] --> nsystems_working_memory_registry_py
  i_nCapacityPolicyManager_enforce_limitssystems_working_memory_p["CapacityPolicyManager.enforce_limits"] --> nsystems_working_memory_registry_py
  i_nCapacityPolicyManager_enforce_limitssystems_working_memory_p["CapacityPolicyManager.enforce_limits"] --> nsystems_working_memory_registry_py
  i_nWorkingMemorySystem___init__systems_working_memory_system_py["WorkingMemorySystem.__init__"] --> nsystems_working_memory_registry_py
  i_nWorkingMemorySystem___init__systems_working_memory_system_py["WorkingMemorySystem.__init__"] --> nsystems_working_memory_registry_py
  i_nWorkingMemorySystem_initializesystems_working_memory_system_["WorkingMemorySystem.initialize"] --> nsystems_working_memory_registry_py
  i_nWorkingMemorySystem_update_node_statussystems_working_memory["WorkingMemorySystem.update_node_status"] --> nsystems_working_memory_registry_py
  i_nWorkingMemorySystem_update_statesystems_working_memory_syste["WorkingMemorySystem.update_state"] --> nsystems_working_memory_registry_py
  i_nWorkingMemorySystem_update_statesystems_working_memory_syste["WorkingMemorySystem.update_state"] --> nsystems_working_memory_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ReferenceHandle.__post_init__` L25 -> `InvalidReferenceError` [CALL/LIVE_WIRED]
1. `ReferenceHandle.__post_init__` L27 -> `InvalidReferenceError` [CALL/LIVE_WIRED]
1. `ReferenceHandle.__post_init__` L29 -> `InvalidReferenceError` [CALL/LIVE_WIRED]
1. `ReferenceHandle.__post_init__` L31 -> `InvalidReferenceError` [CALL/LIVE_WIRED]
1. `ReferenceHandle.__post_init__` L35 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.__post_init__` L54 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.__post_init__` L58 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.__post_init__` L62 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.__post_init__` L66 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.boost_activation` L72 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.set_attention_weight` L77 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceMetadata.decay` L82 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceRegistry.add_or_boost` L97 -> `InvalidReferenceStateError` [CALL/LIVE_WIRED]
1. `ReferenceRegistry.add_or_boost` L103 -> `DuplicateReferenceError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract handle pointing to a knowledge node in an external system. Decouples Working Memory from raw UUID schemas.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 18 verified out-edge(s) and 19 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ReferenceMetadata.boost_activation` L70, `ReferenceMetadata.set_attention_weight` L75, `ReferenceMetadata.decay` L80, `ReferenceRegistry.touch` L144.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/working_memory/system.py`

### Q1. WHAT IS IT?

- Path: `systems/working_memory/system.py:1-353` (verified length 353 lines, 15882 bytes).
- Classes: `WorkingMemorySystem` L21-352 (bases: IWorkingMemorySystem, 15 methods).
- Owned state: instance attributes `WorkingMemorySystem._lock` L28, `WorkingMemorySystem._registry` L29, `WorkingMemorySystem.policy_manager` L30, `WorkingMemorySystem.decay_processor` L31, `WorkingMemorySystem.current_cycle_index` L32, `WorkingMemorySystem._is_ready` L33
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 45.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/working_memory/system.py` x5 (e.g. `WorkingMemorySystem._serialize_workspace`); `systems/brain_builder.py` x2 (e.g. `WorkingMemorySystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `WorkingMemorySystem.__init__`).

Outgoing callees/channels: `CALL InvalidReferenceError` x6; `CALL SnapshotConsistencyError` x6; `CALL ReferenceRegistry.clear` x3; `CALL WorkingMemorySystem._serialize_workspace` x3; `CALL ReferenceRegistry.get_all` x3; `CALL SubsystemNotReadyError` x2; `CALL WorkingMemorySystem._verify_consistency` x2; `CALL InvalidReferenceStateError` x2; `CALL ReferenceHandle` x2; `CALL ReferenceRegistry.__init__` x1; `CALL ReferenceRegistry` x1; `CALL CapacityPolicyManager.__init__` x1.

Evidence lines: `systems/working_memory/system.py:29 -> systems/working_memory/registry.py:ReferenceRegistry.__init__`, `systems/working_memory/system.py:29 -> systems/working_memory/registry.py:ReferenceRegistry`, `systems/working_memory/system.py:30 -> systems/working_memory/policy.py:CapacityPolicyManager.__init__`, `systems/working_memory/system.py:30 -> systems/working_memory/policy.py:CapacityPolicyManager`, `systems/working_memory/system.py:30 -> systems/working_memory/policy.py:CapacityPolicy`, `systems/working_memory/system.py:31 -> systems/working_memory/decay.py:DecayProcessor`, `systems/working_memory/system.py:42 -> systems/working_memory/registry.py:ReferenceRegistry.clear`, `systems/working_memory/system.py:49 -> systems/working_memory/policy.py:CapacityPolicyManager.adapt_policy`.

```mermaid
flowchart LR
  nWorkingMemorySystem["WorkingMemorySystem (L21-352)"]
  nWorkingMemorySystem___init__ -->|"__init__"| t_nReferenceRegistryReferenceRegistry___init__["ReferenceRegistry.__init__ @systems/working_memory/registry.py"]
  nWorkingMemorySystem___init__ -->|"ReferenceRegistry"| t_nReferenceRegistryReferenceRegistry["ReferenceRegistry @systems/working_memory/registry.py"]
  nWorkingMemorySystem___init__ -->|"__init__"| t_nCapacityPolicyManagerCapacityPolicyManager___init__["CapacityPolicyManager.__init__ @systems/working_memory/policy.py"]
  nWorkingMemorySystem___init__ -->|"CapacityPolicyManager"| t_nCapacityPolicyManagerCapacityPolicyManager["CapacityPolicyManager @systems/working_memory/policy.py"]
  nWorkingMemorySystem___init__ -->|"CapacityPolicy"| t_nCapacityPolicyCapacityPolicy["CapacityPolicy @systems/working_memory/policy.py"]
  nWorkingMemorySystem___init__ -->|"DecayProcessor"| t_nDecayProcessorDecayProcessor["DecayProcessor @systems/working_memory/decay.py"]
  nWorkingMemorySystem_initialize -->|"clear"| t_nReferenceRegistryReferenceRegistry_clear["ReferenceRegistry.clear @systems/working_memory/registry.py"]
  nWorkingMemorySystem_adapt_policy -->|"adapt_policy"| t_nCapacityPolicyManagerCapacityPolicyManager_adapt_policy["CapacityPolicyManager.adapt_policy @systems/working_memory/policy.py"]
  nWorkingMemorySystem_update_node_status -->|"update_node_status"| t_nReferenceRegistryReferenceRegistry_update_node_status["ReferenceRegistry.update_node_status @systems/working_memory/registry.py"]
  nWorkingMemorySystem_get_state -->|"SubsystemNotReadyError"| t_nSubsystemNotReadyErrorSubsystemNotReadyError["SubsystemNotReadyError @systems/working_memory/exceptions.py"]
  nWorkingMemorySystem_get_state -->|"_serialize_workspace"| t_nWorkingMemorySystemWorkingMemorySystem__serialize_workspace["WorkingMemorySystem._serialize_workspace @systems/working_memory/system.py"]
  nWorkingMemorySystem_get_state -->|"_verify_consistency"| t_nWorkingMemorySystemWorkingMemorySystem__verify_consistency["WorkingMemorySystem._verify_consistency @systems/working_memory/system.py"]
  nWorkingMemorySystem_get_state -->|"CognitiveState"| t_nCognitiveStateCognitiveState["CognitiveState @models/cycle_models.py"]
  nWorkingMemorySystem_update_state -->|"SubsystemNotReadyError"| t_nSubsystemNotReadyErrorSubsystemNotReadyError["SubsystemNotReadyError @systems/working_memory/exceptions.py"]
  nWorkingMemorySystem_update_state -.->|"InvalidReferenceError"| t_nInvalidReferenceErrorInvalidReferenceError["InvalidReferenceError @systems/working_memory/exceptions.py"]
  nWorkingMemorySystem_update_state -.->|"InvalidReferenceStateError"| t_nInvalidReferenceStateErrorInvalidReferenceStateError["InvalidReferenceStateError @systems/working_memory/exceptions.py"]
  nWorkingMemorySystem_update_state -.->|"apply_decay"| t_nDecayProcessorDecayProcessor_apply_decay["DecayProcessor.apply_decay @systems/working_memory/decay.py"]
  nWorkingMemorySystem_update_state -.->|"ReferenceHandle"| t_nReferenceHandleReferenceHandle["ReferenceHandle @systems/working_memory/registry.py"]
  nWorkingMemorySystem_update_state -.->|"add_or_boost"| t_nReferenceRegistryReferenceRegistry_add_or_boost["ReferenceRegistry.add_or_boost @systems/working_memory/registry.py"]
  nWorkingMemorySystem_update_state -.->|"enforce_limits"| t_nCapacityPolicyManagerCapacityPolicyManager_enforce_limits["CapacityPolicyManager.enforce_limits @systems/working_memory/policy.py"]
  nWorkingMemorySystem_update_state -.->|"CapacityExceededError"| t_nCapacityExceededErrorCapacityExceededError["CapacityExceededError @systems/working_memory/exceptions.py"]
  nWorkingMemorySystem_update_state -.->|"_serialize_workspace"| t_nWorkingMemorySystemWorkingMemorySystem__serialize_workspace["WorkingMemorySystem._serialize_workspace @systems/working_memory/system.py"]
  nWorkingMemorySystem_update_state -.->|"_verify_consistency"| t_nWorkingMemorySystemWorkingMemorySystem__verify_consistency["WorkingMemorySystem._verify_consistency @systems/working_memory/system.py"]
  nWorkingMemorySystem_shutdown -->|"clear"| t_nReferenceRegistryReferenceRegistry_clear["ReferenceRegistry.clear @systems/working_memory/registry.py"]
  nWorkingMemorySystem_save_workspace_to_disk -.->|"_serialize_workspace"| t_nWorkingMemorySystemWorkingMemorySystem__serialize_workspace["WorkingMemorySystem._serialize_workspace @systems/working_memory/system.py"]
  nWorkingMemorySystem_load_workspace_from_disk -.->|"clear"| t_nReferenceRegistryReferenceRegistry_clear["ReferenceRegistry.clear @systems/working_memory/registry.py"]
  nWorkingMemorySystem_load_workspace_from_disk -.->|"ReferenceHandle"| t_nReferenceHandleReferenceHandle["ReferenceHandle @systems/working_memory/registry.py"]
  nWorkingMemorySystem_load_workspace_from_disk -.->|"ReferenceMetadata"| t_nReferenceMetadataReferenceMetadata["ReferenceMetadata @systems/working_memory/registry.py"]
  nWorkingMemorySystem__serialize_workspace -->|"get_all"| t_nReferenceRegistryReferenceRegistry_get_all["ReferenceRegistry.get_all @systems/working_memory/registry.py"]
  nWorkingMemorySystem__verify_consistency -->|"SnapshotConsistencyError"| t_nSnapshotConsistencyErrorSnapshotConsistencyError["SnapshotConsistencyError @systems/working_memory/exceptions.py"]
  nWorkingMemorySystem_get_health_status -.->|"get_rss_bytes"| t_nRSSMemoryEstimatorRSSMemoryEstimator_get_rss_bytes["RSSMemoryEstimator.get_rss_bytes @systems/common/resource_estimators.py"]
  nWorkingMemorySystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nWorkingMemorySystem_get_summary -->|"get_all"| t_nReferenceRegistryReferenceRegistry_get_all["ReferenceRegistry.get_all @systems/working_memory/registry.py"]
  nWorkingMemorySystem_get_active_items -->|"get_all"| t_nReferenceRegistryReferenceRegistry_get_all["ReferenceRegistry.get_all @systems/working_memory/registry.py"]
  i_nSubsystemResolver_get_working_memory_systemsystems_brain_bui["SubsystemResolver.get_working_memory_system"] --> nsystems_working_memory_system_py
  i_nSubsystemResolver_get_working_memory_systemsystems_brain_bui["SubsystemResolver.get_working_memory_system"] --> nsystems_working_memory_system_py
  i_nSubsystemResolver_get_working_memory_systemsystems_language_["SubsystemResolver.get_working_memory_system"] --> nsystems_working_memory_system_py
  i_nSubsystemResolver_get_working_memory_systemsystems_language_["SubsystemResolver.get_working_memory_system"] --> nsystems_working_memory_system_py
  i_nWorkingMemorySystem_get_statesystems_working_memory_system_p["WorkingMemorySystem.get_state"] --> nsystems_working_memory_system_py
  i_nWorkingMemorySystem_get_statesystems_working_memory_system_p["WorkingMemorySystem.get_state"] --> nsystems_working_memory_system_py
  i_nWorkingMemorySystem_update_statesystems_working_memory_syste["WorkingMemorySystem.update_state"] --> nsystems_working_memory_system_py
  i_nWorkingMemorySystem_update_statesystems_working_memory_syste["WorkingMemorySystem.update_state"] --> nsystems_working_memory_system_py
  i_nWorkingMemorySystem_save_workspace_to_disksystems_working_me["WorkingMemorySystem.save_workspace_to_disk"] --> nsystems_working_memory_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `WorkingMemorySystem.__init__` L29 -> `ReferenceRegistry.__init__` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.__init__` L29 -> `ReferenceRegistry` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.__init__` L30 -> `CapacityPolicyManager.__init__` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.__init__` L30 -> `CapacityPolicyManager` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.__init__` L30 -> `CapacityPolicy` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.__init__` L31 -> `DecayProcessor` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.initialize` L42 -> `ReferenceRegistry.clear` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.adapt_policy` L49 -> `CapacityPolicyManager.adapt_policy` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.update_node_status` L57 -> `ReferenceRegistry.update_node_status` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.get_state` L67 -> `SubsystemNotReadyError` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.get_state` L68 -> `WorkingMemorySystem._serialize_workspace` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.get_state` L69 -> `WorkingMemorySystem._verify_consistency` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.get_state` L70 -> `CognitiveState` [CALL/LIVE_WIRED]
1. `WorkingMemorySystem.update_state` L82 -> `SubsystemNotReadyError` [CALL/LIVE_WIRED]

Error path: 7 handler(s) degrade silently (lines 156, 189, 226, 296, 300)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Working Memory subsystem implementation. A passive, zero-ownership active workspace. Synchronized via RLock and transactional updates.*.
- [INFERRED] The file is a systems module wired through 19 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 45 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/working_memory/system.py:156, 226, 296, 300 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/working_memory/system.py:189, 300 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/working_memory/system.py:226 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 156,226,296,300); SILENT_EXCEPT_PASS(x2 @ 189,300); SWALLOWED_RETURN_DEFAULT(x1 @ 226).
- Dead callables in this file: `WorkingMemorySystem.name` L36, `WorkingMemorySystem.initialize` L39, `WorkingMemorySystem.adapt_policy` L46, `WorkingMemorySystem.update_node_status` L51, `WorkingMemorySystem.get_state` L60, `WorkingMemorySystem.update_state` L75, `WorkingMemorySystem.save_workspace_to_disk` L169, `WorkingMemorySystem.load_workspace_from_disk` L197, `WorkingMemorySystem.get_health_status` L285, `WorkingMemorySystem.get_summary` L317.
- 20 conditional wire(s) fire only under feature/config guards: InvalidReferenceError, InvalidReferenceError, InvalidReferenceError, InvalidReferenceError, InvalidReferenceError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *World Model System package initializer. Exports the primary WorldModelSystem for external imports.*

- Path: `systems/world_model/__init__.py:1-7` (verified length 7 lines, 195 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *World Model System package initializer. Exports the primary WorldModelSystem for external imports.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/context/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/context/__init__.py:1-1` (verified length 1 lines, 24 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/context/device_context.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/context/device_context.py:1-41` (verified length 41 lines, 1737 bytes).
- Classes: `DeviceContextManager` L6-41 (bases: object, 6 methods).
- Owned state: instance attributes `DeviceContextManager.devices` L13
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x2 (e.g. `DeviceContextManager.__init__`).

```mermaid
flowchart LR
  nDeviceContextManager["DeviceContextManager (L6-41)"]
  i_nWorldModelSystem___init__systems_world_model_system_py_53___["WorldModelSystem.__init__"] --> nsystems_world_model_context_device_context_py
  i_nWorldModelSystem___init__systems_world_model_system_py_53___["WorldModelSystem.__init__"] --> nsystems_world_model_context_device_context_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors registered device sessions, capacities, network connectivity status, and identifies the Current Active Body (Brain -> Laptop: ACTIVE, Phone: CONNECTED). Isolates hardware APIs from the cognit*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DeviceContextManager.register_device` L15, `DeviceContextManager.set_active_body` L19, `DeviceContextManager.get_active_body` L28, `DeviceContextManager.get_device` L35, `DeviceContextManager.get_all_devices` L39.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/context/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/context/manager.py:1-35` (verified length 35 lines, 1292 bytes).
- Classes: `ContextManager` L3-35 (bases: object, 7 methods).
- Owned state: instance attributes `ContextManager.active_tags` L8, `ContextManager.context_attributes` L9
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x4 (e.g. `ContextManager.__init__`).

```mermaid
flowchart LR
  nContextManager["ContextManager (L3-35)"]
  i_nWorldModelSystem___init__systems_world_model_system_py_52___["WorldModelSystem.__init__"] --> nsystems_world_model_context_manager_py
  i_nWorldModelSystem___init__systems_world_model_system_py_52___["WorldModelSystem.__init__"] --> nsystems_world_model_context_manager_py
  i_nWorldModelSystem_initializesystems_world_model_system_py_77_["WorldModelSystem.initialize"] --> nsystems_world_model_context_manager_py
  i_nWorldModelSystem_get_snapshotsystems_world_model_system_py_2["WorldModelSystem.get_snapshot"] --> nsystems_world_model_context_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks and aggregates user, task, session, and conversation context layers.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ContextManager.add_active_tags` L11, `ContextManager.remove_active_tags` L15, `ContextManager.set_context_attribute` L24, `ContextManager.get_context_attribute` L28.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/exceptions.py:1-11` (verified length 11 lines, 383 bytes).
- Classes: `ConflictResolutionTimeout` L1-3 (bases: Exception, 0 methods); `EntityResolutionError` L5-7 (bases: Exception, 0 methods); `TransactionLockTimeout` L9-11 (bases: Exception, 0 methods).
- Owned state: module-level definitions only (3 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nConflictResolutionTimeout["ConflictResolutionTimeout (L1-3)"]
  nEntityResolutionError["EntityResolutionError (L5-7)"]
  nTransactionLockTimeout["TransactionLockTimeout (L9-11)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Raised when conflict resolution fails to settle within cycle bounds.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/belief.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/belief.py:1-51` (verified length 51 lines, 2092 bytes).
- Classes: `BeliefUpdates` L4-51 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/conflict/resolver.py` x3 (e.g. `BeliefUpdates.get_evidence_weight`); `systems/world_model/pipeline/delta_pipeline.py` x2 (e.g. `BeliefUpdates.get_evidence_weight`); `systems/world_model/pipeline/resolution.py` x2 (e.g. `BeliefUpdates.calculate_confidence`); `systems/world_model/graph/belief.py` x1 (e.g. `BeliefUpdates.get_evidence_weight`); `systems/world_model/pipeline/conflict/confidence.py` x1 (e.g. `BeliefUpdates.append_to_timeline`).

Outgoing callees/channels: `CALL BeliefUpdates.get_evidence_weight` x1.

Evidence lines: `systems/world_model/graph/belief.py:37 -> systems/world_model/graph/belief.py:BeliefUpdates.get_evidence_weight`.

```mermaid
flowchart LR
  nBeliefUpdates["BeliefUpdates (L4-51)"]
  nBeliefUpdates_calculate_confidence -->|"get_evidence_weight"| t_nBeliefUpdatesBeliefUpdates_get_evidence_weight["BeliefUpdates.get_evidence_weight @systems/world_model/graph/belief.py"]
  i_nBeliefUpdates_calculate_confidencesystems_world_model_graph_["BeliefUpdates.calculate_confidence"] --> nsystems_world_model_graph_belief_py
  i_nBeliefConfidenceUpdater_update_entity_beliefsystems_world_mo["BeliefConfidenceUpdater.update_entity_belief"] --> nsystems_world_model_graph_belief_py
  i_nConflictResolver_resolve_conflicting_entitiessystems_world_m["ConflictResolver.resolve_conflicting_entities"] --> nsystems_world_model_graph_belief_py
  i_nConflictResolver_resolve_conflicting_entitiessystems_world_m["ConflictResolver.resolve_conflicting_entities"] --> nsystems_world_model_graph_belief_py
  i_nConflictResolver_resolve_conflicting_entitiessystems_world_m["ConflictResolver.resolve_conflicting_entities"] --> nsystems_world_model_graph_belief_py
  i_nWorldDeltaPipeline_get_adjusted_decay_constantsystems_world_["WorldDeltaPipeline.get_adjusted_decay_constant"] --> nsystems_world_model_graph_belief_py
  i_nWorldDeltaPipeline_apply_temporal_decaysystems_world_model_p["WorldDeltaPipeline.apply_temporal_decay"] --> nsystems_world_model_graph_belief_py
  i_nEntityResolver_resolvesystems_world_model_pipeline_resolutio["EntityResolver.resolve"] --> nsystems_world_model_graph_belief_py
  i_nEntityResolver_resolvesystems_world_model_pipeline_resolutio["EntityResolver.resolve"] --> nsystems_world_model_graph_belief_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BeliefUpdates.calculate_confidence` L37 -> `BeliefUpdates.get_evidence_weight` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Computes aggregated confidence scores and manages history timelines. Formula: Confidence = 1.0 - Product(1.0 - W_i)*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BeliefUpdates.calibrate_sensor` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/graph/core_graph.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/core_graph.py:1-197` (verified length 197 lines, 9862 bytes).
- Classes: `CoreGraph` L14-197 (bases: object, 23 methods).
- Owned state: instance attributes `CoreGraph.lock` L25, `CoreGraph.entity_store` L26, `CoreGraph.relationship_store` L27, `CoreGraph.entity_index` L30, `CoreGraph.relationship_index` L31, `CoreGraph.spatial_index` L32, `CoreGraph.temporal_index` L33, `CoreGraph.context_index` L34
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 89.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x15 (e.g. `CoreGraph.__init__`); `systems/world_model/graph/core_graph.py` x2 (e.g. `CoreGraph.remove_relationship`).

Outgoing callees/channels: `CALL GraphLock.read_lock` x14; `CALL GraphLock.write_lock` x8; `CALL EntityStore.get_entity` x4; `CALL RelationshipStore.get_relationship` x3; `CALL EntityIndex.index_entity` x2; `CALL SpatialIndex.index_entity` x2; `CALL TemporalIndex.index_entity` x2; `CALL ContextIndex.index_entity` x2; `CALL EntityIndex.deindex_entity` x2; `CALL SpatialIndex.deindex_entity` x2; `CALL TemporalIndex.deindex_entity` x2; `CALL ContextIndex.deindex_entity` x2.

Evidence lines: `systems/world_model/graph/core_graph.py:25 -> systems/world_model/graph/graph_lock.py:GraphLock.__init__`, `systems/world_model/graph/core_graph.py:25 -> systems/world_model/graph/graph_lock.py:GraphLock`, `systems/world_model/graph/core_graph.py:26 -> systems/world_model/graph/entity_store.py:EntityStore.__init__`, `systems/world_model/graph/core_graph.py:26 -> systems/world_model/graph/entity_store.py:EntityStore`, `systems/world_model/graph/core_graph.py:27 -> systems/world_model/graph/relationship_store.py:RelationshipStore.__init__`, `systems/world_model/graph/core_graph.py:27 -> systems/world_model/graph/relationship_store.py:RelationshipStore`, `systems/world_model/graph/core_graph.py:30 -> systems/world_model/graph/indexes/entity_index.py:EntityIndex.__init__`, `systems/world_model/graph/core_graph.py:30 -> systems/world_model/graph/indexes/entity_index.py:EntityIndex`.

```mermaid
flowchart LR
  nCoreGraph["CoreGraph (L14-197)"]
  nCoreGraph___init__ -->|"__init__"| t_nGraphLockGraphLock___init__["GraphLock.__init__ @systems/world_model/graph/graph_lock.py"]
  nCoreGraph___init__ -->|"GraphLock"| t_nGraphLockGraphLock["GraphLock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph___init__ -->|"__init__"| t_nEntityStoreEntityStore___init__["EntityStore.__init__ @systems/world_model/graph/entity_store.py"]
  nCoreGraph___init__ -->|"EntityStore"| t_nEntityStoreEntityStore["EntityStore @systems/world_model/graph/entity_store.py"]
  nCoreGraph___init__ -->|"__init__"| t_nRelationshipStoreRelationshipStore___init__["RelationshipStore.__init__ @systems/world_model/graph/relationship_store.py"]
  nCoreGraph___init__ -->|"RelationshipStore"| t_nRelationshipStoreRelationshipStore["RelationshipStore @systems/world_model/graph/relationship_store.py"]
  nCoreGraph___init__ -->|"__init__"| t_nEntityIndexEntityIndex___init__["EntityIndex.__init__ @systems/world_model/graph/indexes/entity_index.py"]
  nCoreGraph___init__ -->|"EntityIndex"| t_nEntityIndexEntityIndex["EntityIndex @systems/world_model/graph/indexes/entity_index.py"]
  nCoreGraph___init__ -->|"__init__"| t_nRelationshipIndexRelationshipIndex___init__["RelationshipIndex.__init__ @systems/world_model/graph/indexes/relationship_index.py"]
  nCoreGraph___init__ -->|"RelationshipIndex"| t_nRelationshipIndexRelationshipIndex["RelationshipIndex @systems/world_model/graph/indexes/relationship_index.py"]
  nCoreGraph___init__ -->|"__init__"| t_nSpatialIndexSpatialIndex___init__["SpatialIndex.__init__ @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph___init__ -->|"SpatialIndex"| t_nSpatialIndexSpatialIndex["SpatialIndex @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph___init__ -->|"__init__"| t_nTemporalIndexTemporalIndex___init__["TemporalIndex.__init__ @systems/long_term_memory/index/temporal_index.py"]
  nCoreGraph___init__ -->|"TemporalIndex"| t_nTemporalIndexTemporalIndex["TemporalIndex @systems/world_model/graph/indexes/temporal_index.py"]
  nCoreGraph___init__ -->|"__init__"| t_nContextIndexContextIndex___init__["ContextIndex.__init__ @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph___init__ -->|"ContextIndex"| t_nContextIndexContextIndex["ContextIndex @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph_add_entity -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_add_entity -->|"add_entity"| t_nEntityStoreEntityStore_add_entity["EntityStore.add_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_add_entity -->|"index_entity"| t_nEntityIndexEntityIndex_index_entity["EntityIndex.index_entity @systems/world_model/graph/indexes/entity_index.py"]
  nCoreGraph_add_entity -->|"index_entity"| t_nSpatialIndexSpatialIndex_index_entity["SpatialIndex.index_entity @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph_add_entity -->|"index_entity"| t_nTemporalIndexTemporalIndex_index_entity["TemporalIndex.index_entity @systems/world_model/graph/indexes/temporal_index.py"]
  nCoreGraph_add_entity -->|"index_entity"| t_nContextIndexContextIndex_index_entity["ContextIndex.index_entity @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph_update_entity -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_update_entity -->|"get_entity"| t_nEntityStoreEntityStore_get_entity["EntityStore.get_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_update_entity -->|"deindex_entity"| t_nEntityIndexEntityIndex_deindex_entity["EntityIndex.deindex_entity @systems/world_model/graph/indexes/entity_index.py"]
  nCoreGraph_update_entity -->|"deindex_entity"| t_nSpatialIndexSpatialIndex_deindex_entity["SpatialIndex.deindex_entity @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph_update_entity -->|"deindex_entity"| t_nTemporalIndexTemporalIndex_deindex_entity["TemporalIndex.deindex_entity @systems/world_model/graph/indexes/temporal_index.py"]
  nCoreGraph_update_entity -->|"deindex_entity"| t_nContextIndexContextIndex_deindex_entity["ContextIndex.deindex_entity @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph_update_entity -->|"update_entity"| t_nEntityStoreEntityStore_update_entity["EntityStore.update_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_update_entity -->|"index_entity"| t_nEntityIndexEntityIndex_index_entity["EntityIndex.index_entity @systems/world_model/graph/indexes/entity_index.py"]
  nCoreGraph_update_entity -->|"index_entity"| t_nSpatialIndexSpatialIndex_index_entity["SpatialIndex.index_entity @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph_update_entity -->|"index_entity"| t_nTemporalIndexTemporalIndex_index_entity["TemporalIndex.index_entity @systems/world_model/graph/indexes/temporal_index.py"]
  nCoreGraph_update_entity -->|"index_entity"| t_nContextIndexContextIndex_index_entity["ContextIndex.index_entity @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph_remove_entity -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_remove_entity -->|"get_entity"| t_nEntityStoreEntityStore_get_entity["EntityStore.get_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_remove_entity -->|"get_relationships_by_source"| t_nRelationshipStoreRelationshipStore_get_relationships_by_sour["RelationshipStore.get_relationships_by_source @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_remove_entity -->|"get_relationships_by_target"| t_nRelationshipStoreRelationshipStore_get_relationships_by_targ["RelationshipStore.get_relationships_by_target @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_remove_entity -->|"remove_relationship"| t_nCoreGraphCoreGraph_remove_relationship["CoreGraph.remove_relationship @systems/world_model/graph/core_graph.py"]
  nCoreGraph_remove_entity -->|"deindex_entity"| t_nEntityIndexEntityIndex_deindex_entity["EntityIndex.deindex_entity @systems/world_model/graph/indexes/entity_index.py"]
  nCoreGraph_remove_entity -->|"deindex_entity"| t_nSpatialIndexSpatialIndex_deindex_entity["SpatialIndex.deindex_entity @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph_remove_entity -->|"deindex_entity"| t_nTemporalIndexTemporalIndex_deindex_entity["TemporalIndex.deindex_entity @systems/world_model/graph/indexes/temporal_index.py"]
  nCoreGraph_remove_entity -->|"deindex_entity"| t_nContextIndexContextIndex_deindex_entity["ContextIndex.deindex_entity @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph_remove_entity -->|"remove_entity"| t_nEntityStoreEntityStore_remove_entity["EntityStore.remove_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_archive_entity -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_archive_entity -->|"get_entity"| t_nEntityStoreEntityStore_get_entity["EntityStore.get_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_archive_entity -->|"update_entity"| t_nCoreGraphCoreGraph_update_entity["CoreGraph.update_entity @systems/world_model/graph/core_graph.py"]
  nCoreGraph_get_entity -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entity -->|"get_entity"| t_nEntityStoreEntityStore_get_entity["EntityStore.get_entity @systems/world_model/graph/entity_store.py"]
  nCoreGraph_add_relationship -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_add_relationship -->|"add_relationship"| t_nRelationshipStoreRelationshipStore_add_relationship["RelationshipStore.add_relationship @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_add_relationship -->|"index_relationship"| t_nRelationshipIndexRelationshipIndex_index_relationship["RelationshipIndex.index_relationship @systems/world_model/graph/indexes/relationship_index.py"]
  nCoreGraph_update_relationship -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_update_relationship -->|"get_relationship"| t_nRelationshipStoreRelationshipStore_get_relationship["RelationshipStore.get_relationship @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_update_relationship -->|"deindex_relationship"| t_nRelationshipIndexRelationshipIndex_deindex_relationship["RelationshipIndex.deindex_relationship @systems/world_model/graph/indexes/relationship_index.py"]
  nCoreGraph_update_relationship -->|"update_relationship"| t_nRelationshipStoreRelationshipStore_update_relationship["RelationshipStore.update_relationship @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_update_relationship -->|"index_relationship"| t_nRelationshipIndexRelationshipIndex_index_relationship["RelationshipIndex.index_relationship @systems/world_model/graph/indexes/relationship_index.py"]
  nCoreGraph_remove_relationship -->|"write_lock"| t_nGraphLockGraphLock_write_lock["GraphLock.write_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_remove_relationship -->|"get_relationship"| t_nRelationshipStoreRelationshipStore_get_relationship["RelationshipStore.get_relationship @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_remove_relationship -->|"deindex_relationship"| t_nRelationshipIndexRelationshipIndex_deindex_relationship["RelationshipIndex.deindex_relationship @systems/world_model/graph/indexes/relationship_index.py"]
  nCoreGraph_remove_relationship -->|"remove_relationship"| t_nRelationshipStoreRelationshipStore_remove_relationship["RelationshipStore.remove_relationship @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_get_relationship -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_relationship -->|"get_relationship"| t_nRelationshipStoreRelationshipStore_get_relationship["RelationshipStore.get_relationship @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_get_all_entities -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_all_entities -->|"get_all_entities"| t_nEntityStoreEntityStore_get_all_entities["EntityStore.get_all_entities @systems/world_model/graph/entity_store.py"]
  nCoreGraph_get_all_relationships -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_all_relationships -->|"get_all_relationships"| t_nRelationshipStoreRelationshipStore_get_all_relationships["RelationshipStore.get_all_relationships @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_get_outward_relationships -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_outward_relationships -->|"get_relationships_by_source"| t_nRelationshipStoreRelationshipStore_get_relationships_by_sour["RelationshipStore.get_relationships_by_source @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_get_inward_relationships -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_inward_relationships -->|"get_relationships_by_target"| t_nRelationshipStoreRelationshipStore_get_relationships_by_targ["RelationshipStore.get_relationships_by_target @systems/world_model/graph/relationship_store.py"]
  nCoreGraph_get_entities_by_type -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_by_class -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_by_layer -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_by_creator -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_by_name -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_by_tag -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_by_tag -->|"get_entities_by_tag"| t_nContextIndexContextIndex_get_entities_by_tag["ContextIndex.get_entities_by_tag @systems/world_model/graph/indexes/context_index.py"]
  nCoreGraph_get_entities_near -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  nCoreGraph_get_entities_near -->|"get_entities_near"| t_nSpatialIndexSpatialIndex_get_entities_near["SpatialIndex.get_entities_near @systems/world_model/graph/indexes/spatial_index.py"]
  nCoreGraph_get_most_recent_entities -->|"read_lock"| t_nGraphLockGraphLock_read_lock["GraphLock.read_lock @systems/world_model/graph/graph_lock.py"]
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_core_graph_py
  i_nCoreGraph_archive_entitysystems_world_model_graph_core_graph["CoreGraph.archive_entity"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem___init__systems_world_model_system_py_39___["WorldModelSystem.__init__"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem___init__systems_world_model_system_py_39___["WorldModelSystem.__init__"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem__restore_graph_from_sqlitesystems_world_mod["WorldModelSystem._restore_graph_from_sqlite"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem__restore_graph_from_sqlitesystems_world_mod["WorldModelSystem._restore_graph_from_sqlite"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem_get_snapshotsystems_world_model_system_py_2["WorldModelSystem.get_snapshot"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem_get_snapshotsystems_world_model_system_py_2["WorldModelSystem.get_snapshot"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem_get_realitysystems_world_model_system_py_34["WorldModelSystem.get_reality"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem_synchronizesystems_world_model_system_py_38["WorldModelSystem.synchronize"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem_synchronizesystems_world_model_system_py_39["WorldModelSystem.synchronize"] --> nsystems_world_model_graph_core_graph_py
  i_nWorldModelSystem_updatesystems_world_model_system_py_441____["WorldModelSystem.update"] --> nsystems_world_model_graph_core_graph_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CoreGraph.__init__` L25 -> `GraphLock.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L25 -> `GraphLock` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L26 -> `EntityStore.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L26 -> `EntityStore` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L27 -> `RelationshipStore.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L27 -> `RelationshipStore` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L30 -> `EntityIndex.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L30 -> `EntityIndex` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L31 -> `RelationshipIndex.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L31 -> `RelationshipIndex` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L32 -> `SpatialIndex.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L32 -> `SpatialIndex` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L33 -> `TemporalIndex.__init__` [CALL/LIVE_WIRED]
1. `CoreGraph.__init__` L33 -> `TemporalIndex` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Main database repository orchestrator for the World Graph. Ensures absolute transactional consistency and thread safety. Complexity Targets:   - Entity lookup: O(1)   - Relationship lookup: O(1)-O(log*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 89 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CoreGraph.archive_entity` L82, `CoreGraph.get_entity` L94, `CoreGraph.get_relationship` L123, `CoreGraph.get_outward_relationships` L138, `CoreGraph.get_inward_relationships` L143, `CoreGraph.get_entities_by_type` L148, `CoreGraph.get_entities_by_class` L153, `CoreGraph.get_entities_by_layer` L158, `CoreGraph.get_entities_by_creator` L163, `CoreGraph.get_entities_by_name` L168.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 13 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/graph/entity_store.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/entity_store.py:1-42` (verified length 42 lines, 1837 bytes).
- Classes: `EntityStore` L5-42 (bases: object, 7 methods).
- Owned state: instance attributes `EntityStore._entities` L12
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x11 (e.g. `EntityStore.__init__`).

```mermaid
flowchart LR
  nEntityStore["EntityStore (L5-42)"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_26["CoreGraph.__init__"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_26["CoreGraph.__init__"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_add_entitysystems_world_model_graph_core_graph_py_["CoreGraph.add_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_archive_entitysystems_world_model_graph_core_graph["CoreGraph.archive_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_get_entitysystems_world_model_graph_core_graph_py_["CoreGraph.get_entity"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_get_all_entitiessystems_world_model_graph_core_gra["CoreGraph.get_all_entities"] --> nsystems_world_model_graph_entity_store_py
  i_nCoreGraph_clearsystems_world_model_graph_core_graph_py_191__["CoreGraph.clear"] --> nsystems_world_model_graph_entity_store_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *In-memory storage for Entity nodes in the World Graph. This component handles low-level CRUD operations*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/graph_lock.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/graph_lock.py:1-50` (verified length 50 lines, 1737 bytes).
- Classes: `GraphLock` L5-50 (bases: object, 3 methods).
- Owned state: instance attributes `GraphLock._lock` L11, `GraphLock._read_ready` L12, `GraphLock._write_owner` L13, `GraphLock._write_count` L14, `GraphLock._readers` L15
- Concurrency evidence: none detected
- In-edges: 24, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x24 (e.g. `GraphLock.__init__`).

```mermaid
flowchart LR
  nGraphLock["GraphLock (L5-50)"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_25["CoreGraph.__init__"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_25["CoreGraph.__init__"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_add_entitysystems_world_model_graph_core_graph_py_["CoreGraph.add_entity"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_archive_entitysystems_world_model_graph_core_graph["CoreGraph.archive_entity"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_get_entitysystems_world_model_graph_core_graph_py_["CoreGraph.get_entity"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_add_relationshipsystems_world_model_graph_core_gra["CoreGraph.add_relationship"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_update_relationshipsystems_world_model_graph_core_["CoreGraph.update_relationship"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_remove_relationshipsystems_world_model_graph_core_["CoreGraph.remove_relationship"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_get_relationshipsystems_world_model_graph_core_gra["CoreGraph.get_relationship"] --> nsystems_world_model_graph_graph_lock_py
  i_nCoreGraph_get_all_entitiessystems_world_model_graph_core_gra["CoreGraph.get_all_entities"] --> nsystems_world_model_graph_graph_lock_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Re-entrant locking policies for thread-safe concurrent operations, supporting multiple concurrent readers and exclusive writers.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 24 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/indexes/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/indexes/__init__.py:1-1` (verified length 1 lines, 24 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/indexes/context_index.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/indexes/context_index.py:1-33` (verified length 33 lines, 1176 bytes).
- Classes: `ContextIndex` L5-33 (bases: object, 5 methods).
- Owned state: instance attributes `ContextIndex.by_tag` L11
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x8 (e.g. `ContextIndex.__init__`).

```mermaid
flowchart LR
  nContextIndex["ContextIndex (L5-33)"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_34["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_34["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph_add_entitysystems_world_model_graph_core_graph_py_["CoreGraph.add_entity"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph_get_entities_by_tagsystems_world_model_graph_core_["CoreGraph.get_entities_by_tag"] --> nsystems_world_model_graph_indexes_context_index_py
  i_nCoreGraph_clearsystems_world_model_graph_core_graph_py_197__["CoreGraph.clear"] --> nsystems_world_model_graph_indexes_context_index_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Indexes entities by task, session, and conversation context tags. Complexity Target: Context lookup O(1).*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/indexes/entity_index.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/indexes/entity_index.py:1-48` (verified length 48 lines, 1995 bytes).
- Classes: `EntityIndex` L5-48 (bases: object, 4 methods).
- Owned state: instance attributes `EntityIndex.by_class` L11, `EntityIndex.by_layer` L12, `EntityIndex.by_type` L13, `EntityIndex.by_creator` L14, `EntityIndex.by_name` L15
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x7 (e.g. `EntityIndex.__init__`).

```mermaid
flowchart LR
  nEntityIndex["EntityIndex (L5-48)"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_30["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_entity_index_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_30["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_entity_index_py
  i_nCoreGraph_add_entitysystems_world_model_graph_core_graph_py_["CoreGraph.add_entity"] --> nsystems_world_model_graph_indexes_entity_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_entity_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_entity_index_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_indexes_entity_index_py
  i_nCoreGraph_clearsystems_world_model_graph_core_graph_py_193__["CoreGraph.clear"] --> nsystems_world_model_graph_indexes_entity_index_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Indexes entities by class label, reality layer, type, creator, and name to support O(1) query lookups.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/indexes/relationship_index.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/indexes/relationship_index.py:1-24` (verified length 24 lines, 921 bytes).
- Classes: `RelationshipIndex` L5-24 (bases: object, 4 methods).
- Owned state: instance attributes `RelationshipIndex.by_type` L10
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x7 (e.g. `RelationshipIndex.__init__`).

```mermaid
flowchart LR
  nRelationshipIndex["RelationshipIndex (L5-24)"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_31["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_relationship_index_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_31["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_relationship_index_py
  i_nCoreGraph_add_relationshipsystems_world_model_graph_core_gra["CoreGraph.add_relationship"] --> nsystems_world_model_graph_indexes_relationship_index_py
  i_nCoreGraph_update_relationshipsystems_world_model_graph_core_["CoreGraph.update_relationship"] --> nsystems_world_model_graph_indexes_relationship_index_py
  i_nCoreGraph_update_relationshipsystems_world_model_graph_core_["CoreGraph.update_relationship"] --> nsystems_world_model_graph_indexes_relationship_index_py
  i_nCoreGraph_remove_relationshipsystems_world_model_graph_core_["CoreGraph.remove_relationship"] --> nsystems_world_model_graph_indexes_relationship_index_py
  i_nCoreGraph_clearsystems_world_model_graph_core_graph_py_194__["CoreGraph.clear"] --> nsystems_world_model_graph_indexes_relationship_index_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Indexes relationship edges by RelationshipType.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/indexes/spatial_index.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/indexes/spatial_index.py:1-60` (verified length 60 lines, 2386 bytes).
- Classes: `SpatialIndex` L5-60 (bases: object, 7 methods).
- Owned state: instance attributes `SpatialIndex.grid` L11, `SpatialIndex.entity_to_cell` L12
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x8 (e.g. `SpatialIndex.__init__`); `systems/world_model/graph/indexes/spatial_index.py` x4 (e.g. `SpatialIndex._get_cell_key`).

Outgoing callees/channels: `CALL SpatialIndex._get_cell_key` x2; `CALL SpatialIndex.deindex_entity` x1; `CALL SpatialIndex.index_entity` x1.

Evidence lines: `systems/world_model/graph/indexes/spatial_index.py:23 -> systems/world_model/graph/indexes/spatial_index.py:SpatialIndex._get_cell_key`, `systems/world_model/graph/indexes/spatial_index.py:40 -> systems/world_model/graph/indexes/spatial_index.py:SpatialIndex.deindex_entity`, `systems/world_model/graph/indexes/spatial_index.py:41 -> systems/world_model/graph/indexes/spatial_index.py:SpatialIndex.index_entity`, `systems/world_model/graph/indexes/spatial_index.py:45 -> systems/world_model/graph/indexes/spatial_index.py:SpatialIndex._get_cell_key`.

```mermaid
flowchart LR
  nSpatialIndex["SpatialIndex (L5-60)"]
  nSpatialIndex_index_entity -->|"_get_cell_key"| t_nSpatialIndexSpatialIndex__get_cell_key["SpatialIndex._get_cell_key @systems/world_model/graph/indexes/spatial_index.py"]
  nSpatialIndex_update_entity -->|"deindex_entity"| t_nSpatialIndexSpatialIndex_deindex_entity["SpatialIndex.deindex_entity @systems/world_model/graph/indexes/spatial_index.py"]
  nSpatialIndex_update_entity -->|"index_entity"| t_nSpatialIndexSpatialIndex_index_entity["SpatialIndex.index_entity @systems/world_model/graph/indexes/spatial_index.py"]
  nSpatialIndex_get_entities_near -->|"_get_cell_key"| t_nSpatialIndexSpatialIndex__get_cell_key["SpatialIndex._get_cell_key @systems/world_model/graph/indexes/spatial_index.py"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_32["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_32["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph_add_entitysystems_world_model_graph_core_graph_py_["CoreGraph.add_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph_get_entities_nearsystems_world_model_graph_core_gr["CoreGraph.get_entities_near"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nCoreGraph_clearsystems_world_model_graph_core_graph_py_195__["CoreGraph.clear"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nSpatialIndex_index_entitysystems_world_model_graph_indexes_s["SpatialIndex.index_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nSpatialIndex_update_entitysystems_world_model_graph_indexes_["SpatialIndex.update_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nSpatialIndex_update_entitysystems_world_model_graph_indexes_["SpatialIndex.update_entity"] --> nsystems_world_model_graph_indexes_spatial_index_py
  i_nSpatialIndex_get_entities_nearsystems_world_model_graph_inde["SpatialIndex.get_entities_near"] --> nsystems_world_model_graph_indexes_spatial_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SpatialIndex.index_entity` L23 -> `SpatialIndex._get_cell_key` [CALL/LIVE_WIRED]
1. `SpatialIndex.update_entity` L40 -> `SpatialIndex.deindex_entity` [CALL/LIVE_WIRED]
1. `SpatialIndex.update_entity` L41 -> `SpatialIndex.index_entity` [CALL/LIVE_WIRED]
1. `SpatialIndex.get_entities_near` L45 -> `SpatialIndex._get_cell_key` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Partitions the 3D space into 1m x 1m x 1m grid cells for fast proximity lookups. Complexity Target: Spatial search O(log N).*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SpatialIndex.update_entity` L38.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/graph/indexes/temporal_index.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/indexes/temporal_index.py:1-51` (verified length 51 lines, 2210 bytes).
- Classes: `TemporalIndex` L5-51 (bases: object, 7 methods).
- Owned state: instance attributes `TemporalIndex.by_version` L11, `TemporalIndex.last_observed_dict` L12
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x7 (e.g. `TemporalIndex`); `systems/world_model/graph/indexes/temporal_index.py` x2 (e.g. `TemporalIndex._normalize_id`); `systems/long_term_memory/system.py` x1 (e.g. `TemporalIndex.clear`).

Outgoing callees/channels: `CALL TemporalIndex._normalize_id` x2.

Evidence lines: `systems/world_model/graph/indexes/temporal_index.py:28 -> systems/world_model/graph/indexes/temporal_index.py:TemporalIndex._normalize_id`, `systems/world_model/graph/indexes/temporal_index.py:38 -> systems/world_model/graph/indexes/temporal_index.py:TemporalIndex._normalize_id`.

```mermaid
flowchart LR
  nTemporalIndex["TemporalIndex (L5-51)"]
  nTemporalIndex_index_entity -->|"_normalize_id"| t_nTemporalIndexTemporalIndex__normalize_id["TemporalIndex._normalize_id @systems/world_model/graph/indexes/temporal_index.py"]
  nTemporalIndex_deindex_entity -->|"_normalize_id"| t_nTemporalIndexTemporalIndex__normalize_id["TemporalIndex._normalize_id @systems/world_model/graph/indexes/temporal_index.py"]
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_33["CoreGraph.__init__"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph_add_entitysystems_world_model_graph_core_graph_py_["CoreGraph.add_entity"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph_update_entitysystems_world_model_graph_core_graph_["CoreGraph.update_entity"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph_get_most_recent_entitiessystems_world_model_graph_["CoreGraph.get_most_recent_entities"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nCoreGraph_clearsystems_world_model_graph_core_graph_py_196__["CoreGraph.clear"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nTemporalIndex_index_entitysystems_world_model_graph_indexes_["TemporalIndex.index_entity"] --> nsystems_world_model_graph_indexes_temporal_index_py
  i_nTemporalIndex_deindex_entitysystems_world_model_graph_indexe["TemporalIndex.deindex_entity"] --> nsystems_world_model_graph_indexes_temporal_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TemporalIndex.index_entity` L28 -> `TemporalIndex._normalize_id` [CALL/LIVE_WIRED]
1. `TemporalIndex.deindex_entity` L38 -> `TemporalIndex._normalize_id` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Indexes entities by observation timestamps and version IDs. Supports O(1) temporal and recency sorting using insertion-ordered dicts.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TemporalIndex.last_observed_list` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/graph/relationship_store.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/relationship_store.py:1-105` (verified length 105 lines, 4640 bytes).
- Classes: `RelationshipStore` L5-105 (bases: object, 10 methods).
- Owned state: instance attributes `RelationshipStore._relationships` L11, `RelationshipStore._source_to_rels` L12, `RelationshipStore._target_to_rels` L13
- Concurrency evidence: none detected
- In-edges: 16, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/core_graph.py` x14 (e.g. `RelationshipStore.__init__`); `systems/world_model/graph/relationship_store.py` x2 (e.g. `RelationshipStore._remove_from_indexes`).

Outgoing callees/channels: `CALL RelationshipStore._remove_from_indexes` x2.

Evidence lines: `systems/world_model/graph/relationship_store.py:44 -> systems/world_model/graph/relationship_store.py:RelationshipStore._remove_from_indexes`, `systems/world_model/graph/relationship_store.py:65 -> systems/world_model/graph/relationship_store.py:RelationshipStore._remove_from_indexes`.

```mermaid
flowchart LR
  nRelationshipStore["RelationshipStore (L5-105)"]
  nRelationshipStore_update_relationship -->|"_remove_from_indexes"| t_nRelationshipStoreRelationshipStore__remove_from_indexes["RelationshipStore._remove_from_indexes @systems/world_model/graph/relationship_store.py"]
  nRelationshipStore_remove_relationship -->|"_remove_from_indexes"| t_nRelationshipStoreRelationshipStore__remove_from_indexes["RelationshipStore._remove_from_indexes @systems/world_model/graph/relationship_store.py"]
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_27["CoreGraph.__init__"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_27["CoreGraph.__init__"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_remove_entitysystems_world_model_graph_core_graph_["CoreGraph.remove_entity"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_add_relationshipsystems_world_model_graph_core_gra["CoreGraph.add_relationship"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_update_relationshipsystems_world_model_graph_core_["CoreGraph.update_relationship"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_update_relationshipsystems_world_model_graph_core_["CoreGraph.update_relationship"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_remove_relationshipsystems_world_model_graph_core_["CoreGraph.remove_relationship"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_remove_relationshipsystems_world_model_graph_core_["CoreGraph.remove_relationship"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_get_relationshipsystems_world_model_graph_core_gra["CoreGraph.get_relationship"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_get_all_relationshipssystems_world_model_graph_cor["CoreGraph.get_all_relationships"] --> nsystems_world_model_graph_relationship_store_py
  i_nCoreGraph_get_outward_relationshipssystems_world_model_graph["CoreGraph.get_outward_relationships"] --> nsystems_world_model_graph_relationship_store_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RelationshipStore.update_relationship` L44 -> `RelationshipStore._remove_from_indexes` [CALL/LIVE_WIRED]
1. `RelationshipStore.remove_relationship` L65 -> `RelationshipStore._remove_from_indexes` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *In-memory storage for Relationship edges in the World Graph. This component manages relationships and fast source/target adjacency lists.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 16 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/graph/spatial.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/spatial.py:1-70` (verified length 70 lines, 2921 bytes).
- Classes: `SpatialMath` L5-70 (bases: object, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/resolution.py` x2 (e.g. `SpatialMath.get_distance`); `systems/world_model/pipeline/conflict/rule_engine.py` x1 (e.g. `SpatialMath.get_distance`).

```mermaid
flowchart LR
  nSpatialMath["SpatialMath (L5-70)"]
  i_nConflictRuleEngine_check_uniqueness_invariantsystems_world_m["ConflictRuleEngine.check_uniqueness_invariant"] --> nsystems_world_model_graph_spatial_py
  i_nEntityResolver_resolvesystems_world_model_pipeline_resolutio["EntityResolver.resolve"] --> nsystems_world_model_graph_spatial_py
  i_nEntityResolver_resolvesystems_world_model_pipeline_resolutio["EntityResolver.resolve"] --> nsystems_world_model_graph_spatial_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates spatial math calculations (overlap, occlusions, velocity trajectory projections).*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SpatialMath.get_bounding_volume` L15, `SpatialMath.get_occlusion_index` L23, `SpatialMath.project_trajectory` L60.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/graph/temporal.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/graph/temporal.py:1-41` (verified length 41 lines, 1678 bytes).
- Classes: `TemporalDecay` L4-41 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/graph/temporal.py` x1 (e.g. `TemporalDecay.get_decay_constant`); `systems/world_model/pipeline/delta_pipeline.py` x1 (e.g. `TemporalDecay.get_decay_constant`).

Outgoing callees/channels: `CALL TemporalDecay.get_decay_constant` x1.

Evidence lines: `systems/world_model/graph/temporal.py:39 -> systems/world_model/graph/temporal.py:TemporalDecay.get_decay_constant`.

```mermaid
flowchart LR
  nTemporalDecay["TemporalDecay (L4-41)"]
  nTemporalDecay_calculate_decayed_confidence -->|"get_decay_constant"| t_nTemporalDecayTemporalDecay_get_decay_constant["TemporalDecay.get_decay_constant @systems/world_model/graph/temporal.py"]
  i_nTemporalDecay_calculate_decayed_confidencesystems_world_mode["TemporalDecay.calculate_decayed_confidence"] --> nsystems_world_model_graph_temporal_py
  i_nWorldDeltaPipeline_get_adjusted_decay_constantsystems_world_["WorldDeltaPipeline.get_adjusted_decay_constant"] --> nsystems_world_model_graph_temporal_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TemporalDecay.calculate_decayed_confidence` L39 -> `TemporalDecay.get_decay_constant` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles temporal timeline decay logic based on entity types. Formula: C(t) = C(t_0) ' e^(-lambda ' delta_t)*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TemporalDecay.calculate_decayed_confidence` L31.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/hooks_registry.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/hooks_registry.py:1-28` (verified length 28 lines, 1169 bytes).
- Classes: `HooksRegistry` L5-28 (bases: object, 5 methods).
- Owned state: instance attributes `HooksRegistry._hooks` L10
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x3 (e.g. `HooksRegistry.__init__`).

```mermaid
flowchart LR
  nHooksRegistry["HooksRegistry (L5-28)"]
  i_nWorldModelSystem___init__systems_world_model_system_py_56___["WorldModelSystem.__init__"] --> nsystems_world_model_hooks_registry_py
  i_nWorldModelSystem___init__systems_world_model_system_py_56___["WorldModelSystem.__init__"] --> nsystems_world_model_hooks_registry_py
  i_nWorldModelSystem_register_phase_hooksystems_world_model_syst["WorldModelSystem.register_phase_hook"] --> nsystems_world_model_hooks_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages registration and execution of phase hooks (Phase 10-15 Prediction, Learning, etc.).*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `HooksRegistry.unregister_hook` L16, `HooksRegistry.trigger_pre_update` L20, `HooksRegistry.trigger_post_update` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/pipeline/conflict/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/conflict/__init__.py:1-1` (verified length 1 lines, 45 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/conflict/confidence.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/conflict/confidence.py:1-24` (verified length 24 lines, 944 bytes).
- Classes: `BeliefConfidenceUpdater` L5-24 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BeliefUpdates.append_to_timeline` x1.

Evidence lines: `systems/world_model/pipeline/conflict/confidence.py:17 -> systems/world_model/graph/belief.py:BeliefUpdates.append_to_timeline`.

```mermaid
flowchart LR
  nBeliefConfidenceUpdater["BeliefConfidenceUpdater (L5-24)"]
  nBeliefConfidenceUpdater_update_entity_belief -->|"append_to_timeline"| t_nBeliefUpdatesBeliefUpdates_append_to_timeline["BeliefUpdates.append_to_timeline @systems/world_model/graph/belief.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BeliefConfidenceUpdater.update_entity_belief` L17 -> `BeliefUpdates.append_to_timeline` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adjusts confidence metrics and builds historical timelines.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BeliefConfidenceUpdater.update_entity_belief` L10.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/pipeline/conflict/resolver.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/conflict/resolver.py:1-45` (verified length 45 lines, 1866 bytes).
- Classes: `ConflictResolver` L6-45 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/delta_pipeline.py` x1 (e.g. `ConflictResolver.resolve_conflicting_entities`).

Outgoing callees/channels: `CALL BeliefUpdates.get_evidence_weight` x2; `CALL BeliefUpdates.append_to_timeline` x1.

Evidence lines: `systems/world_model/pipeline/conflict/resolver.py:20 -> systems/world_model/graph/belief.py:BeliefUpdates.get_evidence_weight`, `systems/world_model/pipeline/conflict/resolver.py:21 -> systems/world_model/graph/belief.py:BeliefUpdates.get_evidence_weight`, `systems/world_model/pipeline/conflict/resolver.py:37 -> systems/world_model/graph/belief.py:BeliefUpdates.append_to_timeline`.

```mermaid
flowchart LR
  nConflictResolver["ConflictResolver (L6-45)"]
  nConflictResolver_resolve_conflicting_entities -->|"get_evidence_weight"| t_nBeliefUpdatesBeliefUpdates_get_evidence_weight["BeliefUpdates.get_evidence_weight @systems/world_model/graph/belief.py"]
  nConflictResolver_resolve_conflicting_entities -->|"append_to_timeline"| t_nBeliefUpdatesBeliefUpdates_append_to_timeline["BeliefUpdates.append_to_timeline @systems/world_model/graph/belief.py"]
  i_nWorldDeltaPipeline__validate_consistencysystems_world_model_["WorldDeltaPipeline._validate_consistency"] --> nsystems_world_model_pipeline_conflict_resolver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConflictResolver.resolve_conflicting_entities` L20 -> `BeliefUpdates.get_evidence_weight` [CALL/LIVE_WIRED]
1. `ConflictResolver.resolve_conflicting_entities` L21 -> `BeliefUpdates.get_evidence_weight` [CALL/LIVE_WIRED]
1. `ConflictResolver.resolve_conflicting_entities` L37 -> `BeliefUpdates.append_to_timeline` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Applies credibility-weighting and chronological rules to resolve logical conflicts.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/conflict/rule_engine.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/conflict/rule_engine.py:1-70` (verified length 70 lines, 2950 bytes).
- Classes: `ConflictRuleEngine` L6-70 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/delta_pipeline.py` x2 (e.g. `ConflictRuleEngine.check_hierarchy_invariant`).

Outgoing callees/channels: `CALL SpatialMath.get_distance` x1.

Evidence lines: `systems/world_model/pipeline/conflict/rule_engine.py:20 -> systems/world_model/graph/spatial.py:SpatialMath.get_distance`.

```mermaid
flowchart LR
  nConflictRuleEngine["ConflictRuleEngine (L6-70)"]
  nConflictRuleEngine_check_uniqueness_invariant -->|"get_distance"| t_nSpatialMathSpatialMath_get_distance["SpatialMath.get_distance @systems/world_model/graph/spatial.py"]
  i_nWorldDeltaPipeline__validate_consistencysystems_world_model_["WorldDeltaPipeline._validate_consistency"] --> nsystems_world_model_pipeline_conflict_rule_engine_py
  i_nWorldDeltaPipeline__validate_consistencysystems_world_model_["WorldDeltaPipeline._validate_consistency"] --> nsystems_world_model_pipeline_conflict_rule_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConflictRuleEngine.check_uniqueness_invariant` L20 -> `SpatialMath.get_distance` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Parses and checks invariant boundaries of the World Graph. Protects the database from circular containments, dual-location anomalies, and state logic conflicts.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/delta_pipeline.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/delta_pipeline.py:1-175` (verified length 175 lines, 9056 bytes).
- Classes: `WorldDeltaPipeline` L11-175 (bases: object, 5 methods).
- Owned state: instance attributes `WorldDeltaPipeline.system` L19
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 11.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/delta_pipeline.py` x3 (e.g. `WorldDeltaPipeline.get_adjusted_decay_constant`); `systems/world_model/system.py` x3 (e.g. `WorldDeltaPipeline.__init__`).

Outgoing callees/channels: `CALL TemporalDecay.get_decay_constant` x1; `CALL BeliefUpdates.get_evidence_weight` x1; `CALL WorldDeltaPipeline.get_adjusted_decay_constant` x1; `CALL BeliefUpdates.append_to_timeline` x1; `CALL WorldDeltaPipeline.apply_temporal_decay` x1; `CALL IngestionPipeline.parse_perceived_reality` x1; `CALL WorldDelta` x1; `CALL WorldDeltaPipeline._validate_consistency` x1; `CALL ConflictRuleEngine.check_hierarchy_invariant` x1; `CALL ConflictRuleEngine.check_uniqueness_invariant` x1; `CALL ConflictResolver.resolve_conflicting_entities` x1.

Evidence lines: `systems/world_model/pipeline/delta_pipeline.py:26 -> systems/world_model/graph/temporal.py:TemporalDecay.get_decay_constant`, `systems/world_model/pipeline/delta_pipeline.py:30 -> systems/world_model/graph/belief.py:BeliefUpdates.get_evidence_weight`, `systems/world_model/pipeline/delta_pipeline.py:58 -> systems/world_model/pipeline/delta_pipeline.py:WorldDeltaPipeline.get_adjusted_decay_constant`, `systems/world_model/pipeline/delta_pipeline.py:74 -> systems/world_model/graph/belief.py:BeliefUpdates.append_to_timeline`, `systems/world_model/pipeline/delta_pipeline.py:92 -> systems/world_model/pipeline/delta_pipeline.py:WorldDeltaPipeline.apply_temporal_decay`, `systems/world_model/pipeline/delta_pipeline.py:95 -> systems/world_model/pipeline/ingestion.py:IngestionPipeline.parse_perceived_reality`, `systems/world_model/pipeline/delta_pipeline.py:101 -> models/cycle_models.py:WorldDelta`, `systems/world_model/pipeline/delta_pipeline.py:131 -> systems/world_model/pipeline/delta_pipeline.py:WorldDeltaPipeline._validate_consistency`.

```mermaid
flowchart LR
  nWorldDeltaPipeline["WorldDeltaPipeline (L11-175)"]
  nWorldDeltaPipeline_get_adjusted_decay_constant -->|"get_decay_constant"| t_nTemporalDecayTemporalDecay_get_decay_constant["TemporalDecay.get_decay_constant @systems/world_model/graph/temporal.py"]
  nWorldDeltaPipeline_get_adjusted_decay_constant -->|"get_evidence_weight"| t_nBeliefUpdatesBeliefUpdates_get_evidence_weight["BeliefUpdates.get_evidence_weight @systems/world_model/graph/belief.py"]
  nWorldDeltaPipeline_apply_temporal_decay -->|"get_adjusted_decay_constant"| t_nWorldDeltaPipelineWorldDeltaPipeline_get_adjusted_decay_cons["WorldDeltaPipeline.get_adjusted_decay_constant @systems/world_model/pipeline/delta_pipeline.py"]
  nWorldDeltaPipeline_apply_temporal_decay -->|"append_to_timeline"| t_nBeliefUpdatesBeliefUpdates_append_to_timeline["BeliefUpdates.append_to_timeline @systems/world_model/graph/belief.py"]
  nWorldDeltaPipeline_process_perception_update -->|"apply_temporal_decay"| t_nWorldDeltaPipelineWorldDeltaPipeline_apply_temporal_decay["WorldDeltaPipeline.apply_temporal_decay @systems/world_model/pipeline/delta_pipeline.py"]
  nWorldDeltaPipeline_process_perception_update -->|"parse_perceived_reality"| t_nIngestionPipelineIngestionPipeline_parse_perceived_reality["IngestionPipeline.parse_perceived_reality @systems/world_model/pipeline/ingestion.py"]
  nWorldDeltaPipeline_process_perception_update -->|"WorldDelta"| t_nWorldDeltaWorldDelta["WorldDelta @models/cycle_models.py"]
  nWorldDeltaPipeline_process_perception_update -->|"_validate_consistency"| t_nWorldDeltaPipelineWorldDeltaPipeline__validate_consistency["WorldDeltaPipeline._validate_consistency @systems/world_model/pipeline/delta_pipeline.py"]
  nWorldDeltaPipeline__validate_consistency -->|"check_hierarchy_invariant"| t_nConflictRuleEngineConflictRuleEngine_check_hierarchy_invaria["ConflictRuleEngine.check_hierarchy_invariant @systems/world_model/pipeline/conflict/rule_engine.py"]
  nWorldDeltaPipeline__validate_consistency -->|"check_uniqueness_invariant"| t_nConflictRuleEngineConflictRuleEngine_check_uniqueness_invari["ConflictRuleEngine.check_uniqueness_invariant @systems/world_model/pipeline/conflict/rule_engine.py"]
  nWorldDeltaPipeline__validate_consistency -->|"resolve_conflicting_entities"| t_nConflictResolverConflictResolver_resolve_conflicting_entitie["ConflictResolver.resolve_conflicting_entities @systems/world_model/pipeline/conflict/resolver.py"]
  i_nWorldDeltaPipeline_apply_temporal_decaysystems_world_model_p["WorldDeltaPipeline.apply_temporal_decay"] --> nsystems_world_model_pipeline_delta_pipeline_py
  i_nWorldDeltaPipeline_process_perception_updatesystems_world_mo["WorldDeltaPipeline.process_perception_update"] --> nsystems_world_model_pipeline_delta_pipeline_py
  i_nWorldDeltaPipeline_process_perception_updatesystems_world_mo["WorldDeltaPipeline.process_perception_update"] --> nsystems_world_model_pipeline_delta_pipeline_py
  i_nWorldModelSystem___init__systems_world_model_system_py_43___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_delta_pipeline_py
  i_nWorldModelSystem___init__systems_world_model_system_py_43___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_delta_pipeline_py
  i_nWorldModelSystem_update_from_perceptionsystems_world_model_s["WorldModelSystem.update_from_perception"] --> nsystems_world_model_pipeline_delta_pipeline_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `WorldDeltaPipeline.get_adjusted_decay_constant` L26 -> `TemporalDecay.get_decay_constant` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.get_adjusted_decay_constant` L30 -> `BeliefUpdates.get_evidence_weight` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.apply_temporal_decay` L58 -> `WorldDeltaPipeline.get_adjusted_decay_constant` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.apply_temporal_decay` L74 -> `BeliefUpdates.append_to_timeline` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.process_perception_update` L92 -> `WorldDeltaPipeline.apply_temporal_decay` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.process_perception_update` L95 -> `IngestionPipeline.parse_perceived_reality` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.process_perception_update` L101 -> `WorldDelta` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline.process_perception_update` L131 -> `WorldDeltaPipeline._validate_consistency` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline._validate_consistency` L157 -> `ConflictRuleEngine.check_hierarchy_invariant` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline._validate_consistency` L171 -> `ConflictRuleEngine.check_uniqueness_invariant` [CALL/LIVE_WIRED]
1. `WorldDeltaPipeline._validate_consistency` L174 -> `ConflictResolver.resolve_conflicting_entities` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Pipeline that parses perceived scene candidates, resolves entities, manages transactional commits, compiles consistent snapshots, and triggers local hooks. Returns immutable WorldSnapshot and WorldDel*.
- [INFERRED] The file is a systems module wired through 11 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 11 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/ingestion.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/ingestion.py:1-95` (verified length 95 lines, 3942 bytes).
- Classes: `IngestionPipeline` L10-95 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/delta_pipeline.py` x1 (e.g. `IngestionPipeline.parse_perceived_reality`).

Outgoing callees/channels: `CALL SpatialState` x1; `CALL TemporalState` x1; `CALL BeliefState` x1; `CALL Entity` x1.

Evidence lines: `systems/world_model/pipeline/ingestion.py:33 -> models/cycle_models.py:SpatialState`, `systems/world_model/pipeline/ingestion.py:42 -> models/cycle_models.py:TemporalState`, `systems/world_model/pipeline/ingestion.py:52 -> models/cycle_models.py:BeliefState`, `systems/world_model/pipeline/ingestion.py:76 -> models/cycle_models.py:Entity`.

```mermaid
flowchart LR
  nIngestionPipeline["IngestionPipeline (L10-95)"]
  nIngestionPipeline_parse_perceived_reality -->|"SpatialState"| t_nSpatialStateSpatialState["SpatialState @models/cycle_models.py"]
  nIngestionPipeline_parse_perceived_reality -->|"TemporalState"| t_nTemporalStateTemporalState["TemporalState @models/cycle_models.py"]
  nIngestionPipeline_parse_perceived_reality -->|"BeliefState"| t_nBeliefStateBeliefState["BeliefState @models/cycle_models.py"]
  nIngestionPipeline_parse_perceived_reality -->|"Entity"| t_nEntityEntity["Entity @models/cycle_models.py"]
  i_nWorldDeltaPipeline_process_perception_updatesystems_world_mo["WorldDeltaPipeline.process_perception_update"] --> nsystems_world_model_pipeline_ingestion_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IngestionPipeline.parse_perceived_reality` L33 -> `SpatialState` [CALL/LIVE_WIRED]
1. `IngestionPipeline.parse_perceived_reality` L42 -> `TemporalState` [CALL/LIVE_WIRED]
1. `IngestionPipeline.parse_perceived_reality` L52 -> `BeliefState` [CALL/LIVE_WIRED]
1. `IngestionPipeline.parse_perceived_reality` L76 -> `Entity` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Ingests PerceivedReality frames from the Perception subsystem and parses them into structured candidate Entity states.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- Violations found in this file:
- **DEFAULT_ZERO x4** at systems/world_model/pipeline/ingestion.py:27, 28, 30, 31 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x4 @ 27,28,30,31).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/resolution.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/resolution.py:1-141` (verified length 141 lines, 7707 bytes).
- Classes: `EntityResolver` L19-141 (bases: object, 1 methods).
- Module functions: `is_valid_spatial_coordinate()` L8.
- Owned state: module-level definitions only (1 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/pipeline/resolution.py` x2 (e.g. `is_valid_spatial_coordinate`); `systems/world_model/system.py` x1 (e.g. `EntityResolver`).

Outgoing callees/channels: `CALL is_valid_spatial_coordinate` x2; `CALL SpatialMath.get_distance` x1; `CALL SpatialMath.calculate_velocity` x1; `CALL BeliefUpdates.calculate_confidence` x1; `CALL BeliefUpdates.append_to_timeline` x1.

Evidence lines: `systems/world_model/pipeline/resolution.py:58 -> systems/world_model/pipeline/resolution.py:is_valid_spatial_coordinate`, `systems/world_model/pipeline/resolution.py:61 -> systems/world_model/pipeline/resolution.py:is_valid_spatial_coordinate`, `systems/world_model/pipeline/resolution.py:62 -> systems/world_model/graph/spatial.py:SpatialMath.get_distance`, `systems/world_model/pipeline/resolution.py:80 -> systems/world_model/graph/spatial.py:SpatialMath.calculate_velocity`, `systems/world_model/pipeline/resolution.py:96 -> systems/world_model/graph/belief.py:BeliefUpdates.calculate_confidence`, `systems/world_model/pipeline/resolution.py:100 -> systems/world_model/graph/belief.py:BeliefUpdates.append_to_timeline`.

```mermaid
flowchart LR
  nEntityResolver["EntityResolver (L19-141)"]
  nis_valid_spatial_coordinate(["is_valid_spatial_coordinate() L8"])
  nEntityResolver_resolve -->|"is_valid_spatial_coordinate"| t_nis_valid_spatial_coordinateis_valid_spatial_coordinate["is_valid_spatial_coordinate @systems/world_model/pipeline/resolution.py"]
  nEntityResolver_resolve -->|"get_distance"| t_nSpatialMathSpatialMath_get_distance["SpatialMath.get_distance @systems/world_model/graph/spatial.py"]
  nEntityResolver_resolve -->|"calculate_velocity"| t_nSpatialMathSpatialMath_calculate_velocity["SpatialMath.calculate_velocity @systems/world_model/graph/spatial.py"]
  nEntityResolver_resolve -->|"calculate_confidence"| t_nBeliefUpdatesBeliefUpdates_calculate_confidence["BeliefUpdates.calculate_confidence @systems/world_model/graph/belief.py"]
  nEntityResolver_resolve -->|"append_to_timeline"| t_nBeliefUpdatesBeliefUpdates_append_to_timeline["BeliefUpdates.append_to_timeline @systems/world_model/graph/belief.py"]
  i_nEntityResolver_resolvesystems_world_model_pipeline_resolutio["EntityResolver.resolve"] --> nsystems_world_model_pipeline_resolution_py
  i_nEntityResolver_resolvesystems_world_model_pipeline_resolutio["EntityResolver.resolve"] --> nsystems_world_model_pipeline_resolution_py
  i_nWorldModelSystem___init__systems_world_model_system_py_42___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_resolution_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EntityResolver.resolve` L58 -> `is_valid_spatial_coordinate` [CALL/LIVE_WIRED]
1. `EntityResolver.resolve` L61 -> `is_valid_spatial_coordinate` [CALL/LIVE_WIRED]
1. `EntityResolver.resolve` L62 -> `SpatialMath.get_distance` [CALL/LIVE_WIRED]
1. `EntityResolver.resolve` L80 -> `SpatialMath.calculate_velocity` [CALL/LIVE_WIRED]
1. `EntityResolver.resolve` L96 -> `BeliefUpdates.calculate_confidence` [CALL/LIVE_WIRED]
1. `EntityResolver.resolve` L100 -> `BeliefUpdates.append_to_timeline` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Performs entity matching, de-duplication, and UUID continuity.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `EntityResolver.resolve` L23.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/pipeline/sync.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/sync.py:1-4` (verified length 4 lines, 285 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/transactions/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/transactions/__init__.py:1-1` (verified length 1 lines, 37 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/transactions/rollback.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/transactions/rollback.py:1-26` (verified length 26 lines, 1127 bytes).
- Classes: `GraphRollback` L4-26 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x1 (e.g. `GraphRollback.execute_rollback`).

```mermaid
flowchart LR
  nGraphRollback["GraphRollback (L4-26)"]
  i_nWorldModelSystem_rollback_to_versionsystems_world_model_syst["WorldModelSystem.rollback_to_version"] --> nsystems_world_model_pipeline_transactions_rollback_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles atomic reversion of entity and relationship states back to historical snapshots.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/pipeline/transactions/transaction_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/transactions/transaction_manager.py:1-144` (verified length 144 lines, 6328 bytes).
- Classes: `TransactionManager` L8-144 (bases: ITransactionManager, 4 methods).
- Owned state: instance attributes `TransactionManager.graph` L15, `TransactionManager.active_transactions` L16, `TransactionManager._tx_lock` L17
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x2 (e.g. `TransactionManager.__init__`); `systems/world_model/pipeline/transactions/transaction_manager.py` x1 (e.g. `TransactionManager.rollback_transaction`).

Outgoing callees/channels: `CALL TransactionManager.rollback_transaction` x1.

Evidence lines: `systems/world_model/pipeline/transactions/transaction_manager.py:94 -> systems/world_model/pipeline/transactions/transaction_manager.py:TransactionManager.rollback_transaction`.

```mermaid
flowchart LR
  nTransactionManager["TransactionManager (L8-144)"]
  nTransactionManager_commit_transaction -.->|"rollback_transaction"| t_nTransactionManagerTransactionManager_rollback_transaction["TransactionManager.rollback_transaction @systems/world_model/pipeline/transactions/transaction_manager.py"]
  i_nTransactionManager_commit_transactionsystems_world_model_pip["TransactionManager.commit_transaction"] --> nsystems_world_model_pipeline_transactions_transaction_manage
  i_nWorldModelSystem___init__systems_world_model_system_py_40___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_transactions_transaction_manage
  i_nWorldModelSystem___init__systems_world_model_system_py_40___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_transactions_transaction_manage
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TransactionManager.commit_transaction` L94 -> `TransactionManager.rollback_transaction` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 92, 113, 122)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages transaction scopes, acquire write locks, commit transitions,  and rollback triggers on failures. Complexity Target: Transaction commit O(log N).*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at systems/world_model/pipeline/transactions/transaction_manager.py:113, 122 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/world_model/pipeline/transactions/transaction_manager.py:92 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 113,122); BROAD_EXCEPT(x1 @ 92).
- Dead callables in this file: `TransactionManager.begin_transaction` L19, `TransactionManager.commit_transaction` L32.
- 1 conditional wire(s) fire only under feature/config guards: TransactionManager.rollback_transaction.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/pipeline/transactions/version_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/pipeline/transactions/version_manager.py:1-38` (verified length 38 lines, 1588 bytes).
- Classes: `VersionManager` L4-38 (bases: object, 5 methods).
- Owned state: instance attributes `VersionManager.max_history_size` L10, `VersionManager.current_version_id` L11, `VersionManager.version_history` L12, `VersionManager.snapshots` L13
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x5 (e.g. `VersionManager.__init__`).

```mermaid
flowchart LR
  nVersionManager["VersionManager (L4-38)"]
  i_nWorldModelSystem___init__systems_world_model_system_py_41___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_transactions_version_manager_py
  i_nWorldModelSystem___init__systems_world_model_system_py_41___["WorldModelSystem.__init__"] --> nsystems_world_model_pipeline_transactions_version_manager_py
  i_nWorldModelSystem_initializesystems_world_model_system_py_75_["WorldModelSystem.initialize"] --> nsystems_world_model_pipeline_transactions_version_manager_py
  i_nWorldModelSystem_rollback_to_versionsystems_world_model_syst["WorldModelSystem.rollback_to_version"] --> nsystems_world_model_pipeline_transactions_version_manager_py
  i_nWorldModelSystem_shutdownsystems_world_model_system_py_499__["WorldModelSystem.shutdown"] --> nsystems_world_model_pipeline_transactions_version_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Increments version counters and maintains a chronological history log ring buffer. Maximum history buffer size is capped to prevent memory leak pollution.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `VersionManager.increment_version` L15, `VersionManager.record_snapshot` L20.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/world_model/query/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/query/__init__.py:1-1` (verified length 1 lines, 38 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/query/cache.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/query/cache.py:1-134` (verified length 134 lines, 5511 bytes).
- Classes: `QueryCache` L8-133 (bases: object, 6 methods).
- Owned state: instance attributes `QueryCache._lock` L16, `QueryCache._maxsize` L17, `QueryCache._cache` L18, `QueryCache._key_entity_ids` L19, `QueryCache._entity_to_keys` L20
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x13 (e.g. `QueryCache.__init__`); `systems/world_model/query/cache.py` x5 (e.g. `QueryCache._get_key`).

Outgoing callees/channels: `CALL QueryCache.set` x3; `CALL QueryCache._get_key` x2.

Evidence lines: `systems/world_model/query/cache.py:38 -> systems/world_model/query/cache.py:QueryCache._get_key`, `systems/world_model/query/cache.py:57 -> systems/world_model/query/cache.py:QueryCache._get_key`, `systems/world_model/query/cache.py:116 -> systems/world_model/query/cache.py:QueryCache.set`, `systems/world_model/query/cache.py:118 -> systems/world_model/query/cache.py:QueryCache.set`, `systems/world_model/query/cache.py:123 -> systems/world_model/query/cache.py:QueryCache.set`.

```mermaid
flowchart LR
  nQueryCache["QueryCache (L8-133)"]
  nQueryCache_get -->|"_get_key"| t_nQueryCacheQueryCache__get_key["QueryCache._get_key @systems/world_model/query/cache.py"]
  nQueryCache_set -->|"_get_key"| t_nQueryCacheQueryCache__get_key["QueryCache._get_key @systems/world_model/query/cache.py"]
  nQueryCache_invalidate_entity -->|"set"| t_nQueryCacheQueryCache_set["QueryCache.set @systems/world_model/query/cache.py"]
  i_nQueryCache_getsystems_world_model_query_cache_py_38____syste["QueryCache.get"] --> nsystems_world_model_query_cache_py
  i_nQueryCache_setsystems_world_model_query_cache_py_57____syste["QueryCache.set"] --> nsystems_world_model_query_cache_py
  i_nQueryCache_invalidate_entitysystems_world_model_query_cache_["QueryCache.invalidate_entity"] --> nsystems_world_model_query_cache_py
  i_nQueryCache_invalidate_entitysystems_world_model_query_cache_["QueryCache.invalidate_entity"] --> nsystems_world_model_query_cache_py
  i_nQueryCache_invalidate_entitysystems_world_model_query_cache_["QueryCache.invalidate_entity"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem___init__systems_world_model_system_py_49___["WorldModelSystem.__init__"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem___init__systems_world_model_system_py_49___["WorldModelSystem.__init__"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem_initializesystems_world_model_system_py_76_["WorldModelSystem.initialize"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem_querysystems_world_model_system_py_266____s["WorldModelSystem.query"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem_querysystems_world_model_system_py_276____s["WorldModelSystem.query"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem_invalidate_entitysystems_world_model_system["WorldModelSystem.invalidate_entity"] --> nsystems_world_model_query_cache_py
  i_nWorldModelSystem_rollback_to_versionsystems_world_model_syst["WorldModelSystem.rollback_to_version"] --> nsystems_world_model_query_cache_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `QueryCache.get` L38 -> `QueryCache._get_key` [CALL/LIVE_WIRED]
1. `QueryCache.set` L57 -> `QueryCache._get_key` [CALL/LIVE_WIRED]
1. `QueryCache.invalidate_entity` L116 -> `QueryCache.set` [CALL/LIVE_WIRED]
1. `QueryCache.invalidate_entity` L118 -> `QueryCache.set` [CALL/LIVE_WIRED]
1. `QueryCache.invalidate_entity` L123 -> `QueryCache.set` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Query cache for sub-millisecond query results lookup. Complexity Target: Query cache hit O(1). Supports fine-grained entity invalidation to prevent cache thrash. Threads: Thread-safe using threading.L*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/query/executor.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/query/executor.py:1-85` (verified length 85 lines, 3884 bytes).
- Classes: `QueryExecutor` L7-85 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x2 (e.g. `QueryExecutor`).

Outgoing callees/channels: `CALL WorldResult` x1.

Evidence lines: `systems/world_model/query/executor.py:79 -> models/cycle_models.py:WorldResult`.

```mermaid
flowchart LR
  nQueryExecutor["QueryExecutor (L7-85)"]
  nQueryExecutor_execute -->|"WorldResult"| t_nWorldResultWorldResult["WorldResult @models/cycle_models.py"]
  i_nWorldModelSystem___init__systems_world_model_system_py_48___["WorldModelSystem.__init__"] --> nsystems_world_model_query_executor_py
  i_nWorldModelSystem_querysystems_world_model_system_py_273____s["WorldModelSystem.query"] --> nsystems_world_model_query_executor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `QueryExecutor.execute` L79 -> `WorldResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Executes optimized execution plans against the CoreGraph. Ensures safe concurrent read locks are held.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/query/optimizer.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/query/optimizer.py:1-35` (verified length 35 lines, 1565 bytes).
- Classes: `OptimizedExecutionPlan` L4-10 (bases: object, 1 methods); `QueryOptimizer` L12-35 (bases: object, 1 methods).
- Owned state: instance attributes `OptimizedExecutionPlan.query` L9, `OptimizedExecutionPlan.steps` L10
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x2 (e.g. `QueryOptimizer`); `systems/world_model/query/optimizer.py` x1 (e.g. `OptimizedExecutionPlan.__init__`).

Outgoing callees/channels: `CALL OptimizedExecutionPlan.__init__` x1.

Evidence lines: `systems/world_model/query/optimizer.py:19 -> systems/world_model/query/optimizer.py:OptimizedExecutionPlan.__init__`.

```mermaid
flowchart LR
  nOptimizedExecutionPlan["OptimizedExecutionPlan (L4-10)"]
  nQueryOptimizer["QueryOptimizer (L12-35)"]
  nQueryOptimizer_optimize -->|"__init__"| t_nOptimizedExecutionPlanOptimizedExecutionPlan___init__["OptimizedExecutionPlan.__init__ @systems/world_model/query/optimizer.py"]
  i_nQueryOptimizer_optimizesystems_world_model_query_optimizer_p["QueryOptimizer.optimize"] --> nsystems_world_model_query_optimizer_py
  i_nWorldModelSystem___init__systems_world_model_system_py_47___["WorldModelSystem.__init__"] --> nsystems_world_model_query_optimizer_py
  i_nWorldModelSystem_querysystems_world_model_system_py_272____s["WorldModelSystem.query"] --> nsystems_world_model_query_optimizer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `QueryOptimizer.optimize` L19 -> `OptimizedExecutionPlan.__init__` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Performance-optimized query execution plan.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/query/planner.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/query/planner.py:1-61` (verified length 61 lines, 2585 bytes).
- Classes: `QueryExecutionPlan` L6-12 (bases: object, 1 methods); `QueryPlanner` L14-61 (bases: object, 1 methods).
- Owned state: instance attributes `QueryExecutionPlan.query` L11, `QueryExecutionPlan.steps` L12
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x2 (e.g. `QueryPlanner`); `systems/world_model/query/planner.py` x1 (e.g. `QueryExecutionPlan.__init__`).

Outgoing callees/channels: `CALL QueryExecutionPlan.__init__` x1.

Evidence lines: `systems/world_model/query/planner.py:20 -> systems/world_model/query/planner.py:QueryExecutionPlan.__init__`.

```mermaid
flowchart LR
  nQueryExecutionPlan["QueryExecutionPlan (L6-12)"]
  nQueryPlanner["QueryPlanner (L14-61)"]
  nQueryPlanner_plan -->|"__init__"| t_nQueryExecutionPlanQueryExecutionPlan___init__["QueryExecutionPlan.__init__ @systems/world_model/query/planner.py"]
  i_nQueryPlanner_plansystems_world_model_query_planner_py_20____["QueryPlanner.plan"] --> nsystems_world_model_query_planner_py
  i_nWorldModelSystem___init__systems_world_model_system_py_46___["WorldModelSystem.__init__"] --> nsystems_world_model_query_planner_py
  i_nWorldModelSystem_querysystems_world_model_system_py_271____s["WorldModelSystem.query"] --> nsystems_world_model_query_planner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `QueryPlanner.plan` L20 -> `QueryExecutionPlan.__init__` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Structured traversal plan generated by the QueryPlanner.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/world_model/system.py`

### Q1. WHAT IS IT?

- Path: `systems/world_model/system.py:1-542` (verified length 542 lines, 26805 bytes).
- Classes: `WorldModelSystem` L31-541 (bases: IWorldModelSystemV2, 20 methods).
- Owned state: instance attributes `WorldModelSystem._db_path` L38, `WorldModelSystem.graph` L39, `WorldModelSystem.tx_manager` L40, `WorldModelSystem.version_manager` L41, `WorldModelSystem.resolver` L42, `WorldModelSystem.delta_pipeline` L43, `WorldModelSystem.planner` L46, `WorldModelSystem.optimizer` L47, `WorldModelSystem.executor` L48, `WorldModelSystem.cache` L49, `WorldModelSystem.context_manager` L52, `WorldModelSystem.device_context` L53 (+2 more); SQLite handles ['db_path = os.path.join(data_dir, "world_memory.db")', 'with sqlite3.connect(self._db_path) as conn:']
- Concurrency evidence: none detected
- In-edges: 24, out-edges: 98.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/world_model/system.py` x14 (e.g. `WorldModelSystem._restore_graph_from_sqlite`); `systems/language/backup/factory_pre_task001_1792522000.py` x3 (e.g. `WorldModelSystem.__init__`); `systems/language/registry.py` x3 (e.g. `WorldModelSystem.__init__`); `systems/brain_builder.py` x2 (e.g. `WorldModelSystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `WorldModelSystem.__init__`).

Outgoing callees/channels: `CALL WorldModelSystem._record_store_fault` x6; `CALL QueryCache.invalidate_all` x5; `DB_CONNECT sqlite3.connect` x4; `DB_WRITE sqlite3.Cursor.execute` x4; `CALL QueryCache.invalidate_entity` x4; `DB_COMMIT sqlite3.Connection.commit` x3; `CALL WorldModelSystem._init_sqlite_store` x3; `CALL VersionManager.clear` x2; `CALL Entity` x2; `CALL SpatialState` x2; `CALL TemporalState` x2; `CALL BeliefState` x2.

Evidence lines: `systems/world_model/system.py:39 -> systems/world_model/graph/core_graph.py:CoreGraph.__init__`, `systems/world_model/system.py:39 -> systems/world_model/graph/core_graph.py:CoreGraph`, `systems/world_model/system.py:40 -> systems/world_model/pipeline/transactions/transaction_manager.py:TransactionManager.__init__`, `systems/world_model/system.py:40 -> systems/world_model/pipeline/transactions/transaction_manager.py:TransactionManager`, `systems/world_model/system.py:41 -> systems/world_model/pipeline/transactions/version_manager.py:VersionManager.__init__`, `systems/world_model/system.py:41 -> systems/world_model/pipeline/transactions/version_manager.py:VersionManager`, `systems/world_model/system.py:42 -> systems/world_model/pipeline/resolution.py:EntityResolver`, `systems/world_model/system.py:43 -> systems/world_model/pipeline/delta_pipeline.py:WorldDeltaPipeline.__init__`.

```mermaid
flowchart LR
  nWorldModelSystem["WorldModelSystem (L31-541)"]
  nWorldModelSystem___init__ -->|"__init__"| t_nCoreGraphCoreGraph___init__["CoreGraph.__init__ @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem___init__ -->|"CoreGraph"| t_nCoreGraphCoreGraph["CoreGraph @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nTransactionManagerTransactionManager___init__["TransactionManager.__init__ @systems/world_model/pipeline/transactions/transaction_manager.py"]
  nWorldModelSystem___init__ -->|"TransactionManager"| t_nTransactionManagerTransactionManager["TransactionManager @systems/world_model/pipeline/transactions/transaction_manager.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nVersionManagerVersionManager___init__["VersionManager.__init__ @systems/world_model/pipeline/transactions/version_manager.py"]
  nWorldModelSystem___init__ -->|"VersionManager"| t_nVersionManagerVersionManager["VersionManager @systems/world_model/pipeline/transactions/version_manager.py"]
  nWorldModelSystem___init__ -->|"EntityResolver"| t_nEntityResolverEntityResolver["EntityResolver @systems/world_model/pipeline/resolution.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nWorldDeltaPipelineWorldDeltaPipeline___init__["WorldDeltaPipeline.__init__ @systems/world_model/pipeline/delta_pipeline.py"]
  nWorldModelSystem___init__ -->|"WorldDeltaPipeline"| t_nWorldDeltaPipelineWorldDeltaPipeline["WorldDeltaPipeline @systems/world_model/pipeline/delta_pipeline.py"]
  nWorldModelSystem___init__ -->|"QueryPlanner"| t_nQueryPlannerQueryPlanner["QueryPlanner @systems/world_model/query/planner.py"]
  nWorldModelSystem___init__ -->|"QueryOptimizer"| t_nQueryOptimizerQueryOptimizer["QueryOptimizer @systems/world_model/query/optimizer.py"]
  nWorldModelSystem___init__ -->|"QueryExecutor"| t_nQueryExecutorQueryExecutor["QueryExecutor @systems/world_model/query/executor.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nQueryCacheQueryCache___init__["QueryCache.__init__ @systems/world_model/query/cache.py"]
  nWorldModelSystem___init__ -->|"QueryCache"| t_nQueryCacheQueryCache["QueryCache @systems/world_model/query/cache.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nContextManagerContextManager___init__["ContextManager.__init__ @systems/world_model/context/manager.py"]
  nWorldModelSystem___init__ -->|"ContextManager"| t_nContextManagerContextManager["ContextManager @systems/world_model/context/manager.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nDeviceContextManagerDeviceContextManager___init__["DeviceContextManager.__init__ @systems/world_model/context/device_context.py"]
  nWorldModelSystem___init__ -->|"DeviceContextManager"| t_nDeviceContextManagerDeviceContextManager["DeviceContextManager @systems/world_model/context/device_context.py"]
  nWorldModelSystem___init__ -->|"__init__"| t_nHooksRegistryHooksRegistry___init__["HooksRegistry.__init__ @systems/world_model/hooks_registry.py"]
  nWorldModelSystem___init__ -->|"HooksRegistry"| t_nHooksRegistryHooksRegistry["HooksRegistry @systems/world_model/hooks_registry.py"]
  nWorldModelSystem_initialize -->|"clear"| t_nVersionManagerVersionManager_clear["VersionManager.clear @systems/world_model/pipeline/transactions/version_manager.py"]
  nWorldModelSystem_initialize -->|"invalidate_all"| t_nQueryCacheQueryCache_invalidate_all["QueryCache.invalidate_all @systems/world_model/query/cache.py"]
  nWorldModelSystem_initialize -->|"clear"| t_nContextManagerContextManager_clear["ContextManager.clear @systems/world_model/context/manager.py"]
  nWorldModelSystem_initialize -->|"_restore_graph_from_sqlite"| t_nWorldModelSystemWorldModelSystem__restore_graph_from_sqlite["WorldModelSystem._restore_graph_from_sqlite @systems/world_model/system.py"]
  nWorldModelSystem__init_sqlite_store -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nWorldModelSystem__init_sqlite_store -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nWorldModelSystem__init_sqlite_store -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nWorldModelSystem__init_sqlite_store -.->|"_record_store_fault"| t_nWorldModelSystemWorldModelSystem__record_store_fault["WorldModelSystem._record_store_fault @systems/world_model/system.py"]
  nWorldModelSystem__persist_entity_to_sqlite -->|"_init_sqlite_store"| t_nWorldModelSystemWorldModelSystem__init_sqlite_store["WorldModelSystem._init_sqlite_store @systems/world_model/system.py"]
  nWorldModelSystem__persist_entity_to_sqlite -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nWorldModelSystem__persist_entity_to_sqlite -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nWorldModelSystem__persist_entity_to_sqlite -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nWorldModelSystem__persist_entity_to_sqlite -.->|"_record_store_fault"| t_nWorldModelSystemWorldModelSystem__record_store_fault["WorldModelSystem._record_store_fault @systems/world_model/system.py"]
  nWorldModelSystem__restore_graph_from_sqlite -->|"_init_sqlite_store"| t_nWorldModelSystemWorldModelSystem__init_sqlite_store["WorldModelSystem._init_sqlite_store @systems/world_model/system.py"]
  nWorldModelSystem__restore_graph_from_sqlite -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nWorldModelSystem__restore_graph_from_sqlite -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"_record_store_fault"| t_nWorldModelSystemWorldModelSystem__record_store_fault["WorldModelSystem._record_store_fault @systems/world_model/system.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"EntityType"| t_nEntityTypeEntityType["EntityType @models/cycle_models.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"Entity"| t_nEntityEntity["Entity @models/cycle_models.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"SpatialState"| t_nSpatialStateSpatialState["SpatialState @models/cycle_models.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"TemporalState"| t_nTemporalStateTemporalState["TemporalState @models/cycle_models.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"BeliefState"| t_nBeliefStateBeliefState["BeliefState @models/cycle_models.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"update_entity"| t_nCoreGraphCoreGraph_update_entity["CoreGraph.update_entity @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem__restore_graph_from_sqlite -.->|"add_entity"| t_nCoreGraphCoreGraph_add_entity["CoreGraph.add_entity @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem_query -->|"get"| t_nQueryCacheQueryCache_get["QueryCache.get @systems/world_model/query/cache.py"]
  nWorldModelSystem_query -->|"plan"| t_nQueryPlannerQueryPlanner_plan["QueryPlanner.plan @systems/world_model/query/planner.py"]
  nWorldModelSystem_query -->|"optimize"| t_nQueryOptimizerQueryOptimizer_optimize["QueryOptimizer.optimize @systems/world_model/query/optimizer.py"]
  nWorldModelSystem_query -->|"execute"| t_nQueryExecutorQueryExecutor_execute["QueryExecutor.execute @systems/world_model/query/executor.py"]
  nWorldModelSystem_query -->|"set"| t_nQueryCacheQueryCache_set["QueryCache.set @systems/world_model/query/cache.py"]
  nWorldModelSystem_invalidate_entity -->|"invalidate_entity"| t_nQueryCacheQueryCache_invalidate_entity["QueryCache.invalidate_entity @systems/world_model/query/cache.py"]
  nWorldModelSystem_get_snapshot -->|"get_all_entities"| t_nCoreGraphCoreGraph_get_all_entities["CoreGraph.get_all_entities @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem_get_snapshot -->|"get_all_relationships"| t_nCoreGraphCoreGraph_get_all_relationships["CoreGraph.get_all_relationships @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem_get_snapshot -->|"get_active_tags"| t_nContextManagerContextManager_get_active_tags["ContextManager.get_active_tags @systems/world_model/context/manager.py"]
  nWorldModelSystem_get_snapshot -->|"WorldSnapshot"| t_nWorldSnapshotWorldSnapshot["WorldSnapshot @models/cycle_models.py"]
  nWorldModelSystem_rollback_to_version -->|"get_snapshot"| t_nVersionManagerVersionManager_get_snapshot["VersionManager.get_snapshot @systems/world_model/pipeline/transactions/version_manager.py"]
  nWorldModelSystem_rollback_to_version -->|"execute_rollback"| t_nGraphRollbackGraphRollback_execute_rollback["GraphRollback.execute_rollback @systems/world_model/pipeline/transactions/rollback.py"]
  nWorldModelSystem_rollback_to_version -->|"invalidate_entity"| t_nQueryCacheQueryCache_invalidate_entity["QueryCache.invalidate_entity @systems/world_model/query/cache.py"]
  nWorldModelSystem_rollback_to_version -->|"invalidate_all"| t_nQueryCacheQueryCache_invalidate_all["QueryCache.invalidate_all @systems/world_model/query/cache.py"]
  nWorldModelSystem_register_phase_hook -->|"register_hook"| t_nHooksRegistryHooksRegistry_register_hook["HooksRegistry.register_hook @systems/world_model/hooks_registry.py"]
  nWorldModelSystem_update_from_perception -->|"process_perception_update"| t_nWorldDeltaPipelineWorldDeltaPipeline_process_perception_upda["WorldDeltaPipeline.process_perception_update @systems/world_model/pipeline/delta_pipeline.py"]
  nWorldModelSystem_update_from_perception -->|"_persist_entity_to_sqlite"| t_nWorldModelSystemWorldModelSystem__persist_entity_to_sqlite["WorldModelSystem._persist_entity_to_sqlite @systems/world_model/system.py"]
  nWorldModelSystem_update_from_perception -->|"_init_sqlite_store"| t_nWorldModelSystemWorldModelSystem__init_sqlite_store["WorldModelSystem._init_sqlite_store @systems/world_model/system.py"]
  nWorldModelSystem_update_from_perception -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nWorldModelSystem_update_from_perception -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nWorldModelSystem_update_from_perception -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nWorldModelSystem_update_from_perception -.->|"_record_store_fault"| t_nWorldModelSystemWorldModelSystem__record_store_fault["WorldModelSystem._record_store_fault @systems/world_model/system.py"]
  nWorldModelSystem_get_reality -->|"get_all_entities"| t_nCoreGraphCoreGraph_get_all_entities["CoreGraph.get_all_entities @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem_get_reality -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nWorldModelSystem_get_reality -->|"ObjectNode"| t_nObjectNodeObjectNode["ObjectNode @models/knowledge_rep.py"]
  nWorldModelSystem_get_reality -->|"WorldModelRepresentation"| t_nWorldModelRepresentationWorldModelRepresentation["WorldModelRepresentation @models/cycle_models.py"]
  nWorldModelSystem_synchronize -->|"Relationship"| t_nRelationshipRelationship["Relationship @models/cycle_models.py"]
  nWorldModelSystem_synchronize -.->|"add_relationship"| t_nCoreGraphCoreGraph_add_relationship["CoreGraph.add_relationship @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem_synchronize -.->|"update_relationship"| t_nCoreGraphCoreGraph_update_relationship["CoreGraph.update_relationship @systems/world_model/graph/core_graph.py"]
  nWorldModelSystem_synchronize -->|"invalidate_entity"| t_nQueryCacheQueryCache_invalidate_entity["QueryCache.invalidate_entity @systems/world_model/query/cache.py"]
  nWorldModelSystem_synchronize -->|"invalidate_all"| t_nQueryCacheQueryCache_invalidate_all["QueryCache.invalidate_all @systems/world_model/query/cache.py"]
  nWorldModelSystem_synchronize -->|"get_reality"| t_nWorldModelSystemWorldModelSystem_get_reality["WorldModelSystem.get_reality @systems/world_model/system.py"]
  nWorldModelSystem_update -->|"SpatialState"| t_nSpatialStateSpatialState["SpatialState @models/cycle_models.py"]
  i_nSubsystemResolver_get_world_model_systemsystems_brain_builde["SubsystemResolver.get_world_model_system"] --> nsystems_world_model_system_py
  i_nSubsystemResolver_get_world_model_systemsystems_brain_builde["SubsystemResolver.get_world_model_system"] --> nsystems_world_model_system_py
  i_nSubsystemResolver_get_world_model_systemsystems_language_bac["SubsystemResolver.get_world_model_system"] --> nsystems_world_model_system_py
  i_nSubsystemResolver_get_world_model_systemsystems_language_bac["SubsystemResolver.get_world_model_system"] --> nsystems_world_model_system_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_world_model_system_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_world_model_system_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_world_model_system_py
  i_nLanguageRegistry_get_providersystems_language_registry_py_14["LanguageRegistry.get_provider"] --> nsystems_world_model_system_py
  i_nLanguageRegistry_get_providersystems_language_registry_py_14["LanguageRegistry.get_provider"] --> nsystems_world_model_system_py
  i_nLanguageRegistry_get_providersystems_language_registry_py_14["LanguageRegistry.get_provider"] --> nsystems_world_model_system_py
  i_nWorldModelSystem_initializesystems_world_model_system_py_79_["WorldModelSystem.initialize"] --> nsystems_world_model_system_py
  i_nWorldModelSystem__init_sqlite_storesystems_world_model_syste["WorldModelSystem._init_sqlite_store"] --> nsystems_world_model_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `WorldModelSystem.__init__` L39 -> `CoreGraph.__init__` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L39 -> `CoreGraph` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L40 -> `TransactionManager.__init__` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L40 -> `TransactionManager` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L41 -> `VersionManager.__init__` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L41 -> `VersionManager` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L42 -> `EntityResolver` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L43 -> `WorldDeltaPipeline.__init__` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L43 -> `WorldDeltaPipeline` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L46 -> `QueryPlanner` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L47 -> `QueryOptimizer` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L48 -> `QueryExecutor` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L49 -> `QueryCache.__init__` [CALL/LIVE_WIRED]
1. `WorldModelSystem.__init__` L49 -> `QueryCache` [CALL/LIVE_WIRED]

Error path: 15 handler(s) degrade silently (lines 111, 114, 170, 196, 203, 212, 215, 221, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *World Model is the single source of truth for the external world. No subsystem except the World Model may directly mutate world entities. Read operations are optimized over writes.*.
- [INFERRED] The file is a systems module wired through 53 in-scope import(s).
- [INFERRED] Its 15 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 98 verified out-edge(s) and 24 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: immutable snapshots with atomic commit, versus mutable in-place dicts.
- Canon anchor: Laws 3, 6, 9, 12 (single coherent World, present focus) (`01 §3; 02 §3.3 working focus`).
- Violations found in this file:
- **BROAD_EXCEPT x11** at systems/world_model/system.py:114, 170, 257, 196, 203, 212 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x6** at systems/world_model/system.py:224, 226, 227, 246, 414, 415 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SILENT_EXCEPT_PASS x4** at systems/world_model/system.py:111, 372, 479, 513 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x11 @ 114,170,257,196,203,212,221,215,334,509,513); DEFAULT_ZERO(x6 @ 224,226,227,246,414,415); SQLITE_HANDLE(x5 @ 91,95,154,181,330); SILENT_EXCEPT_PASS(x4 @ 111,372,479,513).
- Dead callables in this file: `WorldModelSystem.name` L69, `WorldModelSystem.query` L263, `WorldModelSystem.invalidate_entity` L279, `WorldModelSystem.get_snapshot` L284, `WorldModelSystem.rollback_to_version` L300, `WorldModelSystem.register_phase_hook` L316, `WorldModelSystem.update_from_perception` L320, `WorldModelSystem.synchronize` L363, `WorldModelSystem.update` L407, `WorldModelSystem.get_health_status` L502.
- 24 conditional wire(s) fire only under feature/config guards: sqlite3.Connection.commit, WorldModelSystem._record_store_fault, sqlite3.Connection.commit, WorldModelSystem._record_store_fault, WorldModelSystem._record_store_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 12 dead callable(s) sit inside an otherwise live module.

