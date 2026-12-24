# Slice `s09_systems_long_term_memory_maintenance` — Long-Term Memory + Maintenance

**Files in slice:** 31 | **Lines:** 5438 | **Verified edges:** 332 | **Dead callables:** 89

**Canon anchor:** Laws 7, 10, 15, 19 (episodic provenance, consolidation) — `03 §2 episodic memory; 03 §4.4 consolidation`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/long_term_memory/__init__.py` | 9 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/long_term_memory/abstraction.py` | 442 | 2 | 0 | 11 | 11 | 12 | AST_FULL_SCAN |
| 3 | `systems/long_term_memory/bootstrap.py` | 486 | 2 | 9 | 29 | 15 | 8 | AST_FULL_SCAN |
| 4 | `systems/long_term_memory/exceptions.py` | 27 | 7 | 0 | 0 | 36 | 0 | AST_FULL_SCAN |
| 5 | `systems/long_term_memory/index/goal_index.py` | 50 | 1 | 0 | 3 | 5 | 3 | AST_FULL_SCAN |
| 6 | `systems/long_term_memory/index/graph_index.py` | 66 | 1 | 0 | 3 | 6 | 3 | AST_FULL_SCAN |
| 7 | `systems/long_term_memory/index/identity_index.py` | 67 | 1 | 0 | 5 | 6 | 4 | AST_FULL_SCAN |
| 8 | `systems/long_term_memory/index/keyword_index.py` | 131 | 1 | 0 | 9 | 11 | 4 | AST_FULL_SCAN |
| 9 | `systems/long_term_memory/index/temporal_index.py` | 51 | 1 | 0 | 4 | 5 | 4 | AST_FULL_SCAN |
| 10 | `systems/long_term_memory/index/vector_index.py` | 174 | 1 | 0 | 6 | 9 | 5 | AST_FULL_SCAN |
| 11 | `systems/long_term_memory/pipeline/acquisition.py` | 512 | 17 | 0 | 19 | 17 | 7 | AST_FULL_SCAN |
| 12 | `systems/long_term_memory/pipeline/policy.py` | 28 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 13 | `systems/long_term_memory/pipeline/retrieval.py` | 256 | 1 | 0 | 12 | 9 | 0 | AST_FULL_SCAN |
| 14 | `systems/long_term_memory/pipeline/storage.py` | 197 | 1 | 0 | 22 | 6 | 4 | AST_FULL_SCAN |
| 15 | `systems/long_term_memory/queue/consolidation_queue.py` | 153 | 4 | 0 | 1 | 12 | 0 | AST_FULL_SCAN |
| 16 | `systems/long_term_memory/store/base.py` | 125 | 4 | 0 | 0 | 15 | 0 | AST_FULL_SCAN |
| 17 | `systems/long_term_memory/store/embedding.py` | 810 | 6 | 0 | 28 | 27 | 30 | AST_FULL_SCAN |
| 18 | `systems/long_term_memory/store/episodic.py` | 31 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 19 | `systems/long_term_memory/store/identity_history.py` | 31 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 20 | `systems/long_term_memory/store/procedural.py` | 31 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 21 | `systems/long_term_memory/store/semantic.py` | 31 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 22 | `systems/long_term_memory/store/sqlite_engine.py` | 525 | 2 | 5 | 62 | 28 | 12 | AST_FULL_SCAN |
| 23 | `systems/long_term_memory/system.py` | 453 | 1 | 0 | 95 | 15 | 19 | AST_FULL_SCAN |
| 24 | `systems/maintenance/__init__.py` | 23 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 25 | `systems/maintenance/compression.py` | 85 | 1 | 0 | 3 | 2 | 1 | AST_FULL_SCAN |
| 26 | `systems/maintenance/curiosity.py` | 161 | 1 | 0 | 8 | 2 | 2 | AST_FULL_SCAN |
| 27 | `systems/maintenance/dream_engine.py` | 114 | 1 | 0 | 5 | 3 | 0 | AST_FULL_SCAN |
| 28 | `systems/maintenance/forgetting.py` | 95 | 1 | 0 | 1 | 2 | 2 | AST_FULL_SCAN |
| 29 | `systems/maintenance/morning_planner.py` | 55 | 1 | 0 | 2 | 2 | 1 | AST_FULL_SCAN |
| 30 | `systems/maintenance/policy.py` | 142 | 2 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 31 | `systems/maintenance/reflection.py` | 77 | 1 | 0 | 4 | 2 | 2 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_MEMORY_STORES -.-> nSG_COGNITION
  nSG_MEMORY_STORES -.-> nSG_CONTRACTS
  nSG_MEMORY_STORES --> nSG_CONTRACTS
```


---

## `systems/long_term_memory/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/__init__.py:1-9` (verified length 9 lines, 310 bytes).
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
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/long_term_memory/abstraction.py`

### Q1. WHAT IS IT?

Module docstring: *systems/long_term_memory/abstraction.py  AbstractionEngine — Sleep-Phase Pattern Discovery & Candidate Abstraction Generator.  Architecture Authority:     - AbstractionEngine DISCOVERS patterns. It do*

- Path: `systems/long_term_memory/abstraction.py:1-442` (verified length 442 lines, 20837 bytes).
- Classes: `PatternCluster` L35-43 (bases: object, 2 methods); `AbstractionEngine` L46-442 (bases: object, 13 methods).
- Owned state: instance attributes `PatternCluster.representative_label` L38, `PatternCluster.member_ids` L39, `PatternCluster.similarity_score` L40, `AbstractionEngine._ltm` L64, `AbstractionEngine._candidates_pending_approval` L65, `AbstractionEngine._faults` L66, `AbstractionEngine._last_abstraction_trace` L241
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 11.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/abstraction.py` x6 (e.g. `AbstractionEngine._fetch_nodes`); `systems/long_term_memory/system.py` x5 (e.g. `AbstractionEngine.__init__`).

Outgoing callees/channels: `CALL CandidateAbstractionNode` x2; `CALL TruthMetadata` x2; `CALL AbstractionEngine._fetch_nodes` x1; `CALL AbstractionEngine._discover_clusters` x1; `CALL AbstractionEngine._generate_candidate` x1; `CALL AbstractionEngine._record_fault` x1; `CALL AbstractionEngine._extract_canonical_structural_features` x1; `CALL PatternCluster.__init__` x1; `CALL ConfidenceVector` x1.

Evidence lines: `systems/long_term_memory/abstraction.py:104 -> systems/long_term_memory/abstraction.py:AbstractionEngine._fetch_nodes`, `systems/long_term_memory/abstraction.py:109 -> systems/long_term_memory/abstraction.py:AbstractionEngine._discover_clusters`, `systems/long_term_memory/abstraction.py:115 -> systems/long_term_memory/abstraction.py:AbstractionEngine._generate_candidate`, `systems/long_term_memory/abstraction.py:147 -> models/knowledge_rep.py:CandidateAbstractionNode`, `systems/long_term_memory/abstraction.py:149 -> models/knowledge_rep.py:TruthMetadata`, `systems/long_term_memory/abstraction.py:202 -> systems/long_term_memory/abstraction.py:AbstractionEngine._record_fault`, `systems/long_term_memory/abstraction.py:231 -> systems/long_term_memory/abstraction.py:AbstractionEngine._extract_canonical_structural_features`, `systems/long_term_memory/abstraction.py:271 -> systems/long_term_memory/abstraction.py:PatternCluster.__init__`.

```mermaid
flowchart LR
  nPatternCluster["PatternCluster (L35-43)"]
  nAbstractionEngine["AbstractionEngine (L46-442)"]
  nAbstractionEngine_run_abstraction_pass -->|"_fetch_nodes"| t_nAbstractionEngineAbstractionEngine__fetch_nodes["AbstractionEngine._fetch_nodes @systems/long_term_memory/abstraction.py"]
  nAbstractionEngine_run_abstraction_pass -->|"_discover_clusters"| t_nAbstractionEngineAbstractionEngine__discover_clusters["AbstractionEngine._discover_clusters @systems/long_term_memory/abstraction.py"]
  nAbstractionEngine_run_abstraction_pass -->|"_generate_candidate"| t_nAbstractionEngineAbstractionEngine__generate_candidate["AbstractionEngine._generate_candidate @systems/long_term_memory/abstraction.py"]
  nAbstractionEngine_apply_executive_approval -->|"CandidateAbstractionNode"| t_nCandidateAbstractionNodeCandidateAbstractionNode["CandidateAbstractionNode @models/knowledge_rep.py"]
  nAbstractionEngine_apply_executive_approval -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nAbstractionEngine__fetch_nodes -.->|"_record_fault"| t_nAbstractionEngineAbstractionEngine__record_fault["AbstractionEngine._record_fault @systems/long_term_memory/abstraction.py"]
  nAbstractionEngine__discover_clusters -->|"_extract_canonical_structural_features"| t_nAbstractionEngineAbstractionEngine__extract_canonical_struct["AbstractionEngine._extract_canonical_structural_features @systems/long_term_memory/abstraction.py"]
  nAbstractionEngine__discover_clusters -->|"__init__"| t_nPatternClusterPatternCluster___init__["PatternCluster.__init__ @systems/long_term_memory/abstraction.py"]
  nAbstractionEngine__generate_candidate -->|"ConfidenceVector"| t_nConfidenceVectorConfidenceVector["ConfidenceVector @models/knowledge_rep.py"]
  nAbstractionEngine__generate_candidate -->|"CandidateAbstractionNode"| t_nCandidateAbstractionNodeCandidateAbstractionNode["CandidateAbstractionNode @models/knowledge_rep.py"]
  nAbstractionEngine__generate_candidate -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  i_nAbstractionEngine_run_abstraction_passsystems_long_term_memo["AbstractionEngine.run_abstraction_pass"] --> nsystems_long_term_memory_abstraction_py
  i_nAbstractionEngine_run_abstraction_passsystems_long_term_memo["AbstractionEngine.run_abstraction_pass"] --> nsystems_long_term_memory_abstraction_py
  i_nAbstractionEngine_run_abstraction_passsystems_long_term_memo["AbstractionEngine.run_abstraction_pass"] --> nsystems_long_term_memory_abstraction_py
  i_nAbstractionEngine__fetch_nodessystems_long_term_memory_abstr["AbstractionEngine._fetch_nodes"] --> nsystems_long_term_memory_abstraction_py
  i_nAbstractionEngine__discover_clusterssystems_long_term_memory["AbstractionEngine._discover_clusters"] --> nsystems_long_term_memory_abstraction_py
  i_nAbstractionEngine__discover_clusterssystems_long_term_memory["AbstractionEngine._discover_clusters"] --> nsystems_long_term_memory_abstraction_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_abstraction_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_abstraction_py
  i_nLongTermMemorySystem_retract_belief_cascadesystems_long_term["LongTermMemorySystem.retract_belief_cascade"] --> nsystems_long_term_memory_abstraction_py
  i_nLongTermMemorySystem_induce_generalized_schemasystems_long_t["LongTermMemorySystem.induce_generalized_schema"] --> nsystems_long_term_memory_abstraction_py
  i_nLongTermMemorySystem_transfer_rulesystems_long_term_memory_s["LongTermMemorySystem.transfer_rule"] --> nsystems_long_term_memory_abstraction_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AbstractionEngine.run_abstraction_pass` L104 -> `AbstractionEngine._fetch_nodes` [CALL/LIVE_WIRED]
1. `AbstractionEngine.run_abstraction_pass` L109 -> `AbstractionEngine._discover_clusters` [CALL/LIVE_WIRED]
1. `AbstractionEngine.run_abstraction_pass` L115 -> `AbstractionEngine._generate_candidate` [CALL/LIVE_WIRED]
1. `AbstractionEngine.apply_executive_approval` L147 -> `CandidateAbstractionNode` [CALL/LIVE_WIRED]
1. `AbstractionEngine.apply_executive_approval` L149 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `AbstractionEngine._fetch_nodes` L202 -> `AbstractionEngine._record_fault` [CALL/CONDITIONAL]
1. `AbstractionEngine._discover_clusters` L231 -> `AbstractionEngine._extract_canonical_structural_features` [CALL/LIVE_WIRED]
1. `AbstractionEngine._discover_clusters` L271 -> `PatternCluster.__init__` [CALL/LIVE_WIRED]
1. `AbstractionEngine._generate_candidate` L293 -> `ConfidenceVector` [CALL/LIVE_WIRED]
1. `AbstractionEngine._generate_candidate` L301 -> `CandidateAbstractionNode` [CALL/LIVE_WIRED]
1. `AbstractionEngine._generate_candidate` L303 -> `TruthMetadata` [CALL/LIVE_WIRED]

Error path: 12 handler(s) degrade silently (lines 175, 200, 401, 407, 433)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *systems/long_term_memory/abstraction.py  AbstractionEngine — Sleep-Phase Pattern Discovery & Candidate Abstraction Generator.  Architecture Authority:     - AbstractionEngine DISCOVERS patterns*.
- [INFERRED] Class-level contract: *Represents a discovered cluster of similar knowledge nodes.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] Its 12 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 11 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/long_term_memory/abstraction.py:175, 200, 401, 407, 433, 401 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at systems/long_term_memory/abstraction.py:401, 407, 401, 407 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/long_term_memory/abstraction.py:175 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 175,200,401,407,433,401,407); SILENT_EXCEPT_PASS(x4 @ 401,407,401,407); SWALLOWED_RETURN_DEFAULT(x1 @ 175).
- Dead callables in this file: `AbstractionEngine.get_faults` L80, `AbstractionEngine.run_abstraction_pass` L88, `AbstractionEngine.get_pending_candidates` L123, `AbstractionEngine.apply_executive_approval` L127.
- 1 conditional wire(s) fire only under feature/config guards: AbstractionEngine._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/bootstrap.py`

### Q1. WHAT IS IT?

Module docstring: *systems/long_term_memory/bootstrap.py — Constitution YAML Seed Loader & Atomic Migrator  Loads version-controlled declarative seed files from `config/ultron_constitution/`:   - manifest.yaml   - ontol*

- Path: `systems/long_term_memory/bootstrap.py:1-486` (verified length 486 lines, 19290 bytes).
- Classes: `BootstrapValidationError` L44-46 (bases: Exception, 0 methods); `ConstitutionDriftError` L49-51 (bases: Exception, 0 methods).
- Module functions: `get_seed_node_uuid()` L56, `_load_yaml_file()` L63, `_validate_seed_entry()` L76, `build_node_from_seed()` L93, `_ensure_bootstrap_tables()` L239, `_get_stored_bootstrap_info()` L264, `run_bootstrap()` L275, `verify_bootstrap_integrity()` L451, `verify_epistemic_invariants()` L468.
- Owned state: module-level definitions only (2 classes, 9 functions)
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 29.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/bootstrap.py` x7 (e.g. `get_seed_node_uuid`); `boot_manager.py` x4 (e.g. `run_bootstrap`); `run_ultron.py` x3 (e.g. `run_bootstrap`); `systems/long_term_memory/system.py` x1 (e.g. `run_bootstrap`).

Outgoing callees/channels: `DB_WRITE sqlite3.Cursor.execute` x6; `DB_READ sqlite3.Cursor.execute` x3; `CALL ConceptNode` x2; `CALL _load_yaml_file` x2; `CALL get_seed_node_uuid` x1; `CALL TruthSourceEnum.from_string` x1; `CALL TruthStatusEnum.from_string` x1; `CALL PolicyMutabilityEnum.from_string` x1; `CALL TruthMetadata` x1; `CALL ConfidenceVector` x1; `CALL BeliefNode` x1; `CALL RuleNode` x1.

Evidence lines: `systems/long_term_memory/bootstrap.py:95 -> systems/long_term_memory/bootstrap.py:get_seed_node_uuid`, `systems/long_term_memory/bootstrap.py:98 -> models/knowledge_rep.py:TruthSourceEnum.from_string`, `systems/long_term_memory/bootstrap.py:99 -> models/knowledge_rep.py:TruthStatusEnum.from_string`, `systems/long_term_memory/bootstrap.py:100 -> models/knowledge_rep.py:PolicyMutabilityEnum.from_string`, `systems/long_term_memory/bootstrap.py:104 -> models/knowledge_rep.py:TruthMetadata`, `systems/long_term_memory/bootstrap.py:110 -> models/knowledge_rep.py:ConfidenceVector`, `systems/long_term_memory/bootstrap.py:121 -> models/knowledge_rep.py:ConceptNode`, `systems/long_term_memory/bootstrap.py:136 -> models/knowledge_rep.py:BeliefNode`.

```mermaid
flowchart LR
  nBootstrapValidationError["BootstrapValidationError (L44-46)"]
  nConstitutionDriftError["ConstitutionDriftError (L49-51)"]
  nget_seed_node_uuid(["get_seed_node_uuid() L56"])
  n_load_yaml_file(["_load_yaml_file() L63"])
  n_validate_seed_entry(["_validate_seed_entry() L76"])
  nbuild_node_from_seed(["build_node_from_seed() L93"])
  n_ensure_bootstrap_tables(["_ensure_bootstrap_tables() L239"])
  n_get_stored_bootstrap_info(["_get_stored_bootstrap_info() L264"])
  nrun_bootstrap(["run_bootstrap() L275"])
  nverify_bootstrap_integrity(["verify_bootstrap_integrity() L451"])
  nverify_epistemic_invariants(["verify_epistemic_invariants() L468"])
  nbuild_node_from_seed -->|"get_seed_node_uuid"| t_nget_seed_node_uuidget_seed_node_uuid["get_seed_node_uuid @systems/long_term_memory/bootstrap.py"]
  nbuild_node_from_seed -->|"from_string"| t_nTruthSourceEnumTruthSourceEnum_from_string["TruthSourceEnum.from_string @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"from_string"| t_nTruthStatusEnumTruthStatusEnum_from_string["TruthStatusEnum.from_string @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"from_string"| t_nPolicyMutabilityEnumPolicyMutabilityEnum_from_string["PolicyMutabilityEnum.from_string @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"ConfidenceVector"| t_nConfidenceVectorConfidenceVector["ConfidenceVector @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"ConceptNode"| t_nConceptNodeConceptNode["ConceptNode @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"BeliefNode"| t_nBeliefNodeBeliefNode["BeliefNode @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"RuleNode"| t_nRuleNodeRuleNode["RuleNode @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"SkillNode"| t_nSkillNodeSkillNode["SkillNode @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"ObjectNode"| t_nObjectNodeObjectNode["ObjectNode @models/knowledge_rep.py"]
  nbuild_node_from_seed -->|"RelationNode"| t_nRelationNodeRelationNode["RelationNode @models/knowledge_rep.py"]
  n_ensure_bootstrap_tables -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  n_get_stored_bootstrap_info -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nrun_bootstrap -->|"_load_yaml_file"| t_n_load_yaml_file_load_yaml_file["_load_yaml_file @systems/long_term_memory/bootstrap.py"]
  nrun_bootstrap -->|"_validate_seed_entry"| t_n_validate_seed_entry_validate_seed_entry["_validate_seed_entry @systems/long_term_memory/bootstrap.py"]
  nrun_bootstrap -->|"build_node_from_seed"| t_nbuild_node_from_seedbuild_node_from_seed["build_node_from_seed @systems/long_term_memory/bootstrap.py"]
  nrun_bootstrap -->|"_ensure_bootstrap_tables"| t_n_ensure_bootstrap_tables_ensure_bootstrap_tables["_ensure_bootstrap_tables @systems/long_term_memory/bootstrap.py"]
  nrun_bootstrap -->|"_get_stored_bootstrap_info"| t_n_get_stored_bootstrap_info_get_stored_bootstrap_info["_get_stored_bootstrap_info @systems/long_term_memory/bootstrap.py"]
  nrun_bootstrap -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nrun_bootstrap -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nverify_bootstrap_integrity -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nverify_epistemic_invariants -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  i_nBootManager__phase2_boot_brain_and_knowledge_integrityboot_m["BootManager._phase2_boot_brain_and_knowledge_integrity"] --> nsystems_long_term_memory_bootstrap_py
  i_nBootManager__phase2_boot_brain_and_knowledge_integrityboot_m["BootManager._phase2_boot_brain_and_knowledge_integrity"] --> nsystems_long_term_memory_bootstrap_py
  i_nBootManager__phase2_boot_brain_and_knowledge_integrityboot_m["BootManager._phase2_boot_brain_and_knowledge_integrity"] --> nsystems_long_term_memory_bootstrap_py
  i_nBootManager__post_probe3_epistemic_boundsboot_manager_py_420["BootManager._post_probe3_epistemic_bounds"] --> nsystems_long_term_memory_bootstrap_py
  i_nUltronRuntime_bootrun_ultron_py_322____systems_long_term_mem["UltronRuntime.boot"] --> nsystems_long_term_memory_bootstrap_py
  i_nUltronRuntime_bootrun_ultron_py_323____systems_long_term_mem["UltronRuntime.boot"] --> nsystems_long_term_memory_bootstrap_py
  i_nUltronRuntime_bootrun_ultron_py_326____systems_long_term_mem["UltronRuntime.boot"] --> nsystems_long_term_memory_bootstrap_py
  i_nbuild_node_from_seedsystems_long_term_memory_bootstrap_py_95["build_node_from_seed"] --> nbuild_node_from_seed
  i_nrun_bootstrapsystems_long_term_memory_bootstrap_py_290____sy["run_bootstrap"] --> nrun_bootstrap
  i_nrun_bootstrapsystems_long_term_memory_bootstrap_py_305____sy["run_bootstrap"] --> nrun_bootstrap
  i_nrun_bootstrapsystems_long_term_memory_bootstrap_py_313____sy["run_bootstrap"] --> nrun_bootstrap
  i_nrun_bootstrapsystems_long_term_memory_bootstrap_py_314____sy["run_bootstrap"] --> nrun_bootstrap
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `build_node_from_seed` L95 -> `get_seed_node_uuid` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L98 -> `TruthSourceEnum.from_string` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L99 -> `TruthStatusEnum.from_string` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L100 -> `PolicyMutabilityEnum.from_string` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L104 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L110 -> `ConfidenceVector` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L121 -> `ConceptNode` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L136 -> `BeliefNode` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L151 -> `RuleNode` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L167 -> `SkillNode` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L183 -> `ObjectNode` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L199 -> `RelationNode` [CALL/LIVE_WIRED]
1. `build_node_from_seed` L217 -> `ConceptNode` [CALL/LIVE_WIRED]
1. `_ensure_bootstrap_tables` L240 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]

Error path: 8 handler(s) degrade silently (lines 71, 441, 444, 461, 480)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *systems/long_term_memory/bootstrap.py — Constitution YAML Seed Loader & Atomic Migrator  Loads version-controlled declarative seed files from `config/ultron_constitution/`:   - manifest.yaml   - ontol*.
- [INFERRED] Class-level contract: *Raised when a YAML seed file fails schema or epistemic validation.*.
- [INFERRED] The file is a systems module wired through 14 in-scope import(s).
- [INFERRED] Its 8 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 29 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at systems/long_term_memory/bootstrap.py:71, 441, 444, 461, 480 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x2** at systems/long_term_memory/bootstrap.py:461, 480 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SILENT_EXCEPT_PASS x1** at systems/long_term_memory/bootstrap.py:444 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 71,441,444,461,480); SWALLOWED_RETURN_DEFAULT(x2 @ 461,480); SILENT_EXCEPT_PASS(x1 @ 444).
- 1 conditional wire(s) fire only under feature/config guards: sqlite3.Connection.commit.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/long_term_memory/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/exceptions.py:1-27` (verified length 27 lines, 886 bytes).
- Classes: `LongTermMemoryError` L1-3 (bases: Exception, 0 methods); `ValidationError` L5-7 (bases: LongTermMemoryError, 0 methods); `StorageError` L9-11 (bases: LongTermMemoryError, 0 methods); `IndexError` L13-15 (bases: LongTermMemoryError, 0 methods); `IndexOutOfSyncError` L17-19 (bases: IndexError, 0 methods); `TransactionError` L21-23 (bases: LongTermMemoryError, 0 methods); `CrashRecoveryError` L25-27 (bases: LongTermMemoryError, 0 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 36, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/store/sqlite_engine.py` x10 (e.g. `StorageError`); `systems/long_term_memory/pipeline/storage.py` x6 (e.g. `ValidationError`); `systems/long_term_memory/index/identity_index.py` x4 (e.g. `IndexError`); `systems/long_term_memory/index/temporal_index.py` x4 (e.g. `IndexError`); `systems/long_term_memory/index/goal_index.py` x3 (e.g. `IndexError`); `systems/long_term_memory/index/graph_index.py` x3 (e.g. `IndexError`); `systems/long_term_memory/index/keyword_index.py` x3 (e.g. `IndexError`); `systems/long_term_memory/index/vector_index.py` x3 (e.g. `IndexError`).

```mermaid
flowchart LR
  nLongTermMemoryError["LongTermMemoryError (L1-3)"]
  nValidationError["ValidationError (L5-7)"]
  nStorageError["StorageError (L9-11)"]
  nIndexError["IndexError (L13-15)"]
  nIndexOutOfSyncError["IndexOutOfSyncError (L17-19)"]
  nTransactionError["TransactionError (L21-23)"]
  nCrashRecoveryError["CrashRecoveryError (L25-27)"]
  i_nGoalIndex_addsystems_long_term_memory_index_goal_index_py_22["GoalIndex.add"] --> nsystems_long_term_memory_exceptions_py
  i_nGoalIndex_querysystems_long_term_memory_index_goal_index_py_["GoalIndex.query"] --> nsystems_long_term_memory_exceptions_py
  i_nGoalIndex_removesystems_long_term_memory_index_goal_index_py["GoalIndex.remove"] --> nsystems_long_term_memory_exceptions_py
  i_nGraphIndex_addsystems_long_term_memory_index_graph_index_py_["GraphIndex.add"] --> nsystems_long_term_memory_exceptions_py
  i_nGraphIndex_querysystems_long_term_memory_index_graph_index_p["GraphIndex.query"] --> nsystems_long_term_memory_exceptions_py
  i_nGraphIndex_removesystems_long_term_memory_index_graph_index_["GraphIndex.remove"] --> nsystems_long_term_memory_exceptions_py
  i_nIdentityIndex_addsystems_long_term_memory_index_identity_ind["IdentityIndex.add"] --> nsystems_long_term_memory_exceptions_py
  i_nIdentityIndex_querysystems_long_term_memory_index_identity_i["IdentityIndex.query"] --> nsystems_long_term_memory_exceptions_py
  i_nIdentityIndex_get_nodes_by_signaturesystems_long_term_memory["IdentityIndex.get_nodes_by_signature"] --> nsystems_long_term_memory_exceptions_py
  i_nIdentityIndex_removesystems_long_term_memory_index_identity_["IdentityIndex.remove"] --> nsystems_long_term_memory_exceptions_py
  i_nKeywordIndex_addsystems_long_term_memory_index_keyword_index["KeywordIndex.add"] --> nsystems_long_term_memory_exceptions_py
  i_nKeywordIndex_query_textsystems_long_term_memory_index_keywor["KeywordIndex.query_text"] --> nsystems_long_term_memory_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Long-Term Memory subsystem errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 36 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/long_term_memory/index/goal_index.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/index/goal_index.py:1-50` (verified length 50 lines, 1843 bytes).
- Classes: `GoalIndex` L7-50 (bases: IMemoryIndex, 6 methods).
- Owned state: instance attributes `GoalIndex.goals` L14
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x4 (e.g. `GoalIndex.__init__`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `GoalIndex.add`).

Outgoing callees/channels: `CALL IndexError` x3.

Evidence lines: `systems/long_term_memory/index/goal_index.py:22 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/goal_index.py:36 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/goal_index.py:47 -> systems/long_term_memory/exceptions.py:IndexError`.

```mermaid
flowchart LR
  nGoalIndex["GoalIndex (L7-50)"]
  nGoalIndex_add -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nGoalIndex_query -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nGoalIndex_remove -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_index_goal_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_goal_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_goal_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_goal_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_goal_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalIndex.add` L22 -> `IndexError` [CALL/CONDITIONAL]
1. `GoalIndex.query` L36 -> `IndexError` [CALL/CONDITIONAL]
1. `GoalIndex.remove` L47 -> `IndexError` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 21, 35, 46)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Goal index mapping GoalNode priorities, completion states, and active flags  to support goal-directed context retrieval.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/long_term_memory/index/goal_index.py:21, 35, 46 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 21,35,46).
- Dead callables in this file: `GoalIndex.query` L24, `GoalIndex.get_active_goals` L38, `GoalIndex.remove` L42.
- 3 conditional wire(s) fire only under feature/config guards: IndexError, IndexError, IndexError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/index/graph_index.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/index/graph_index.py:1-66` (verified length 66 lines, 2712 bytes).
- Classes: `GraphIndex` L7-66 (bases: IMemoryIndex, 6 methods).
- Owned state: instance attributes `GraphIndex.adjacency` L14, `GraphIndex.relations` L16
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x4 (e.g. `GraphIndex.__init__`); `systems/long_term_memory/pipeline/retrieval.py` x1 (e.g. `GraphIndex.get_neighbors`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `GraphIndex.add`).

Outgoing callees/channels: `CALL IndexError` x3.

Evidence lines: `systems/long_term_memory/index/graph_index.py:25 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/graph_index.py:39 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/graph_index.py:62 -> systems/long_term_memory/exceptions.py:IndexError`.

```mermaid
flowchart LR
  nGraphIndex["GraphIndex (L7-66)"]
  nGraphIndex_add -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nGraphIndex_query -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nGraphIndex_remove -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  i_nRetrievalPipeline__calculate_rank_scoresystems_long_term_mem["RetrievalPipeline._calculate_rank_score"] --> nsystems_long_term_memory_index_graph_index_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_index_graph_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_graph_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_graph_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_graph_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_graph_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GraphIndex.add` L25 -> `IndexError` [CALL/CONDITIONAL]
1. `GraphIndex.query` L39 -> `IndexError` [CALL/CONDITIONAL]
1. `GraphIndex.remove` L62 -> `IndexError` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 24, 38, 61)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Relational graph index that maps nodes and their connection weights (RelationNodes)  to enable fast topological path lookups.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/long_term_memory/index/graph_index.py:24, 38, 61 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 24,38,61).
- Dead callables in this file: `GraphIndex.query` L27, `GraphIndex.remove` L45.
- 3 conditional wire(s) fire only under feature/config guards: IndexError, IndexError, IndexError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/index/identity_index.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/index/identity_index.py:1-67` (verified length 67 lines, 2924 bytes).
- Classes: `IdentityIndex` L7-67 (bases: IMemoryIndex, 6 methods).
- Owned state: instance attributes `IdentityIndex.signature_map` L14, `IdentityIndex.node_signatures` L16
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x4 (e.g. `IdentityIndex.__init__`); `systems/long_term_memory/index/identity_index.py` x1 (e.g. `IdentityIndex.remove`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `IdentityIndex.add`).

Outgoing callees/channels: `CALL IndexError` x4; `CALL IdentityIndex.remove` x1.

Evidence lines: `systems/long_term_memory/index/identity_index.py:22 -> systems/long_term_memory/index/identity_index.py:IdentityIndex.remove`, `systems/long_term_memory/index/identity_index.py:36 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/identity_index.py:45 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/identity_index.py:52 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/identity_index.py:63 -> systems/long_term_memory/exceptions.py:IndexError`.

```mermaid
flowchart LR
  nIdentityIndex["IdentityIndex (L7-67)"]
  nIdentityIndex_add -.->|"remove"| t_nIdentityIndexIdentityIndex_remove["IdentityIndex.remove @systems/long_term_memory/index/identity_index.py"]
  nIdentityIndex_add -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nIdentityIndex_query -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nIdentityIndex_get_nodes_by_signature -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nIdentityIndex_remove -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  i_nIdentityIndex_addsystems_long_term_memory_index_identity_ind["IdentityIndex.add"] --> nsystems_long_term_memory_index_identity_index_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_index_identity_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_identity_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_identity_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_identity_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_identity_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityIndex.add` L22 -> `IdentityIndex.remove` [CALL/CONDITIONAL]
1. `IdentityIndex.add` L36 -> `IndexError` [CALL/CONDITIONAL]
1. `IdentityIndex.query` L45 -> `IndexError` [CALL/CONDITIONAL]
1. `IdentityIndex.get_nodes_by_signature` L52 -> `IndexError` [CALL/CONDITIONAL]
1. `IdentityIndex.remove` L63 -> `IndexError` [CALL/CONDITIONAL]

Error path: 4 handler(s) degrade silently (lines 35, 44, 51, 62)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Identity index mapping SelfState continuous signatures and core identity nodes. Supports continuity check queries and identity relevance matches.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/long_term_memory/index/identity_index.py:35, 44, 51, 62 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 35,44,51,62).
- Dead callables in this file: `IdentityIndex.query` L38, `IdentityIndex.get_nodes_by_signature` L47.
- 5 conditional wire(s) fire only under feature/config guards: IdentityIndex.remove, IndexError, IndexError, IndexError, IndexError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/index/keyword_index.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/index/keyword_index.py:1-131` (verified length 131 lines, 5687 bytes).
- Classes: `KeywordIndex` L21-261 (bases: IMemoryIndex, 8 methods).
- Owned state: instance attributes `KeywordIndex.index` L35, `KeywordIndex.node_texts` L39
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/index/keyword_index.py` x6 (e.g. `KeywordIndex.remove`); `systems/long_term_memory/system.py` x4 (e.g. `KeywordIndex.__init__`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `KeywordIndex.add`).

Outgoing callees/channels: `CALL KeywordIndex._tokenize` x4; `CALL IndexError` x3; `CALL KeywordIndex.remove` x1; `CALL KeywordIndex._get_node_text` x1.

Evidence lines: `systems/long_term_memory/index/keyword_index.py:135 -> systems/long_term_memory/index/keyword_index.py:KeywordIndex.remove`, `systems/long_term_memory/index/keyword_index.py:137 -> systems/long_term_memory/index/keyword_index.py:KeywordIndex._get_node_text`, `systems/long_term_memory/index/keyword_index.py:143 -> systems/long_term_memory/index/keyword_index.py:KeywordIndex._tokenize`, `systems/long_term_memory/index/keyword_index.py:151 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/keyword_index.py:187 -> systems/long_term_memory/index/keyword_index.py:KeywordIndex._tokenize`, `systems/long_term_memory/index/keyword_index.py:209 -> systems/long_term_memory/index/keyword_index.py:KeywordIndex._tokenize`, `systems/long_term_memory/index/keyword_index.py:225 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/keyword_index.py:239 -> systems/long_term_memory/index/keyword_index.py:KeywordIndex._tokenize`.

```mermaid
flowchart LR
  nKeywordIndex["KeywordIndex (L21-261)"]
  nKeywordIndex_add -.->|"remove"| t_nKeywordIndexKeywordIndex_remove["KeywordIndex.remove @systems/long_term_memory/index/keyword_index.py"]
  nKeywordIndex_add -.->|"_get_node_text"| t_nKeywordIndexKeywordIndex__get_node_text["KeywordIndex._get_node_text @systems/long_term_memory/index/keyword_index.py"]
  nKeywordIndex_add -.->|"_tokenize"| t_nKeywordIndexKeywordIndex__tokenize["KeywordIndex._tokenize @systems/long_term_memory/index/keyword_index.py"]
  nKeywordIndex_add -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nKeywordIndex_query_text -.->|"_tokenize"| t_nKeywordIndexKeywordIndex__tokenize["KeywordIndex._tokenize @systems/long_term_memory/index/keyword_index.py"]
  nKeywordIndex_query_text -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nKeywordIndex_remove -.->|"_tokenize"| t_nKeywordIndexKeywordIndex__tokenize["KeywordIndex._tokenize @systems/long_term_memory/index/keyword_index.py"]
  nKeywordIndex_remove -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  i_nKeywordIndex_addsystems_long_term_memory_index_keyword_index["KeywordIndex.add"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nKeywordIndex_addsystems_long_term_memory_index_keyword_index["KeywordIndex.add"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nKeywordIndex_addsystems_long_term_memory_index_keyword_index["KeywordIndex.add"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nKeywordIndex_query_textsystems_long_term_memory_index_keywor["KeywordIndex.query_text"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nKeywordIndex_query_textsystems_long_term_memory_index_keywor["KeywordIndex.query_text"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nKeywordIndex_removesystems_long_term_memory_index_keyword_in["KeywordIndex.remove"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_keyword_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_keyword_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `KeywordIndex.add` L135 -> `KeywordIndex.remove` [CALL/CONDITIONAL]
1. `KeywordIndex.add` L137 -> `KeywordIndex._get_node_text` [CALL/CONDITIONAL]
1. `KeywordIndex.add` L143 -> `KeywordIndex._tokenize` [CALL/CONDITIONAL]
1. `KeywordIndex.add` L151 -> `IndexError` [CALL/CONDITIONAL]
1. `KeywordIndex.query_text` L187 -> `KeywordIndex._tokenize` [CALL/CONDITIONAL]
1. `KeywordIndex.query_text` L209 -> `KeywordIndex._tokenize` [CALL/CONDITIONAL]
1. `KeywordIndex.query_text` L225 -> `IndexError` [CALL/CONDITIONAL]
1. `KeywordIndex.remove` L239 -> `KeywordIndex._tokenize` [CALL/CONDITIONAL]
1. `KeywordIndex.remove` L253 -> `IndexError` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 149, 223, 251)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *BM25/Lexical keyword index that maps terms to node IDs.  Allows exact-match and term frequency search.*.
- [INFERRED] The file is a systems module wired through 11 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 9 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/long_term_memory/index/keyword_index.py:149, 223, 251 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x1** at systems/long_term_memory/index/keyword_index.py:213 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 149,223,251); DEFAULT_ZERO(x1 @ 213).
- Dead callables in this file: `KeywordIndex.query` L155, `KeywordIndex.query_text` L171.
- 9 conditional wire(s) fire only under feature/config guards: KeywordIndex.remove, KeywordIndex._get_node_text, KeywordIndex._tokenize, IndexError, KeywordIndex._tokenize.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/index/temporal_index.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/index/temporal_index.py:1-51` (verified length 51 lines, 2255 bytes).
- Classes: `TemporalIndex` L7-51 (bases: IMemoryIndex, 6 methods).
- Owned state: instance attributes `TemporalIndex.timeline` L14
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x3 (e.g. `TemporalIndex.__init__`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `TemporalIndex.add`); `systems/world_model/graph/core_graph.py` x1 (e.g. `TemporalIndex.__init__`).

Outgoing callees/channels: `CALL IndexError` x4.

Evidence lines: `systems/long_term_memory/index/temporal_index.py:25 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/temporal_index.py:34 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/temporal_index.py:41 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/temporal_index.py:48 -> systems/long_term_memory/exceptions.py:IndexError`.

```mermaid
flowchart LR
  nTemporalIndex["TemporalIndex (L7-51)"]
  nTemporalIndex_add -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nTemporalIndex_query -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nTemporalIndex_get_nodes_in_range -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nTemporalIndex_remove -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_index_temporal_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_temporal_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_temporal_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_temporal_index_py
  i_nCoreGraph___init__systems_world_model_graph_core_graph_py_33["CoreGraph.__init__"] --> nsystems_long_term_memory_index_temporal_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TemporalIndex.add` L25 -> `IndexError` [CALL/CONDITIONAL]
1. `TemporalIndex.query` L34 -> `IndexError` [CALL/CONDITIONAL]
1. `TemporalIndex.get_nodes_in_range` L41 -> `IndexError` [CALL/CONDITIONAL]
1. `TemporalIndex.remove` L48 -> `IndexError` [CALL/CONDITIONAL]

Error path: 4 handler(s) degrade silently (lines 24, 33, 40, 47)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Timeline temporal index tracking chronological order of nodes to support  recency checks and time-window queries.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/long_term_memory/index/temporal_index.py:24, 33, 40, 47 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 24,33,40,47).
- Dead callables in this file: `TemporalIndex.query` L27, `TemporalIndex.get_nodes_in_range` L36, `TemporalIndex.remove` L43.
- 4 conditional wire(s) fire only under feature/config guards: IndexError, IndexError, IndexError, IndexError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/index/vector_index.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/index/vector_index.py:1-174` (verified length 174 lines, 7117 bytes).
- Classes: `VectorIndex` L12-174 (bases: IMemoryIndex, 9 methods).
- Owned state: instance attributes `VectorIndex.provider` L18, `VectorIndex.embeddings` L19, `VectorIndex._cache_dirty` L20, `VectorIndex._cached_len` L21, `VectorIndex._dim_buckets` L22
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x6 (e.g. `VectorIndex.__init__`); `systems/long_term_memory/index/vector_index.py` x2 (e.g. `VectorIndex._get_node_text`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `VectorIndex.add`).

Outgoing callees/channels: `CALL IndexError` x3; `CALL VectorIndex._get_node_text` x1; `CALL IEmbeddingProvider.get_embedding` x1; `CALL VectorIndex._rebuild_cache` x1.

Evidence lines: `systems/long_term_memory/index/vector_index.py:65 -> systems/long_term_memory/index/vector_index.py:VectorIndex._get_node_text`, `systems/long_term_memory/index/vector_index.py:67 -> systems/long_term_memory/store/base.py:IEmbeddingProvider.get_embedding`, `systems/long_term_memory/index/vector_index.py:70 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/vector_index.py:114 -> systems/long_term_memory/index/vector_index.py:VectorIndex._rebuild_cache`, `systems/long_term_memory/index/vector_index.py:130 -> systems/long_term_memory/exceptions.py:IndexError`, `systems/long_term_memory/index/vector_index.py:138 -> systems/long_term_memory/exceptions.py:IndexError`.

```mermaid
flowchart LR
  nVectorIndex["VectorIndex (L12-174)"]
  nVectorIndex_add -.->|"_get_node_text"| t_nVectorIndexVectorIndex__get_node_text["VectorIndex._get_node_text @systems/long_term_memory/index/vector_index.py"]
  nVectorIndex_add -.->|"get_embedding"| t_nIEmbeddingProviderIEmbeddingProvider_get_embedding["IEmbeddingProvider.get_embedding @systems/long_term_memory/store/base.py"]
  nVectorIndex_add -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nVectorIndex_query -.->|"_rebuild_cache"| t_nVectorIndexVectorIndex__rebuild_cache["VectorIndex._rebuild_cache @systems/long_term_memory/index/vector_index.py"]
  nVectorIndex_query -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  nVectorIndex_remove -.->|"IndexError"| t_nIndexErrorIndexError["IndexError @systems/long_term_memory/exceptions.py"]
  i_nVectorIndex_addsystems_long_term_memory_index_vector_index_p["VectorIndex.add"] --> nsystems_long_term_memory_index_vector_index_py
  i_nVectorIndex_querysystems_long_term_memory_index_vector_index["VectorIndex.query"] --> nsystems_long_term_memory_index_vector_index_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_index_vector_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_vector_index_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_index_vector_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_vector_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_vector_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_vector_index_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_index_vector_index_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VectorIndex.add` L65 -> `VectorIndex._get_node_text` [CALL/CONDITIONAL]
1. `VectorIndex.add` L67 -> `IEmbeddingProvider.get_embedding` [CALL/CONDITIONAL]
1. `VectorIndex.add` L70 -> `IndexError` [CALL/CONDITIONAL]
1. `VectorIndex.query` L114 -> `VectorIndex._rebuild_cache` [CALL/CONDITIONAL]
1. `VectorIndex.query` L130 -> `IndexError` [CALL/CONDITIONAL]
1. `VectorIndex.remove` L138 -> `IndexError` [CALL/CONDITIONAL]

Error path: 5 handler(s) degrade silently (lines 69, 129, 137, 155, 171)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *In-memory vector similarity index that maps node IDs to dense embeddings. Allows cosine similarity queries.*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at systems/long_term_memory/index/vector_index.py:69, 129, 137, 155, 171 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 69,129,137,155,171).
- Dead callables in this file: `VectorIndex.query` L100, `VectorIndex.remove` L132.
- 6 conditional wire(s) fire only under feature/config guards: VectorIndex._get_node_text, IEmbeddingProvider.get_embedding, IndexError, VectorIndex._rebuild_cache, IndexError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/pipeline/acquisition.py`

### Q1. WHAT IS IT?

Module docstring: *systems/long_term_memory/pipeline/acquisition.py  15-Stage Master Knowledge Acquisition Pipeline for Universe #1 Brain.  Architectural Authority:     - Nothing enters Long-Term Memory without passing *

- Path: `systems/long_term_memory/pipeline/acquisition.py:1-512` (verified length 512 lines, 21338 bytes).
- Classes: `KnowledgeInputSource` L38-45 (bases: Enum, 0 methods); `AcquisitionInput` L53-59 (bases: object, 0 methods); `AcquisitionResult` L63-70 (bases: object, 0 methods); `Stage1_ObservationExtractor` L77-95 (bases: object, 1 methods); `Stage2_InferenceEngine` L98-123 (bases: object, 1 methods); `Stage3_KnowledgeExtractor` L126-141 (bases: object, 1 methods); `Stage4_CanonicalNormalizer` L144-177 (bases: object, 2 methods); `Stage5_DeduplicationEngine` L180-191 (bases: object, 1 methods); `Stage6_ConflictDetectionEngine` L194-209 (bases: object, 1 methods); `Stage7_RelevantMemoryRecall` L212-229 (bases: object, 1 methods); `Stage8_ReasoningValidationGate` L232-247 (bases: object, 1 methods); `Stage9_UtilityFilter` L250-271 (bases: object, 1 methods).
- Owned state: instance attributes `Stage13_SleepQueueAccumulator._queue` L378, `KnowledgeAcquisitionPipeline._sleep_queue` L418, `KnowledgeAcquisitionPipeline._ltm` L419, `KnowledgeAcquisitionPipeline._s1` L422, `KnowledgeAcquisitionPipeline._s2` L423, `KnowledgeAcquisitionPipeline._s3` L424, `KnowledgeAcquisitionPipeline._s4` L425, `KnowledgeAcquisitionPipeline._s5` L426, `KnowledgeAcquisitionPipeline._s6` L427, `KnowledgeAcquisitionPipeline._s7` L428, `KnowledgeAcquisitionPipeline._s8` L429, `KnowledgeAcquisitionPipeline._s9` L430 (+3 more); SQLite handles ['db_path = os.path.normpath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "Runtime", "core", "evolution_store.db"))', 'with sqlite3.connect(db_path) as conn:']
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 19.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/pipeline/acquisition.py` x13 (e.g. `Stage4_CanonicalNormalizer._ensure_aliases_loaded`); `systems/long_term_memory/system.py` x4 (e.g. `Stage13_SleepQueueAccumulator.__init__`).

Outgoing callees/channels: `CALL ConfidenceVector` x2; `DB_CONNECT sqlite3.connect` x1; `DB_READ sqlite3.Cursor.execute` x1; `CALL Stage4_CanonicalNormalizer._ensure_aliases_loaded` x1; `CALL BeliefNode` x1; `CALL TruthMetadata` x1; `CALL Stage1_ObservationExtractor.extract` x1; `CALL Stage2_InferenceEngine.infer` x1; `CALL Stage3_KnowledgeExtractor.extract` x1; `CALL Stage4_CanonicalNormalizer.normalize` x1; `CALL Stage5_DeduplicationEngine.deduplicate` x1; `CALL Stage6_ConflictDetectionEngine.detect` x1.

Evidence lines: `systems/long_term_memory/pipeline/acquisition.py:161 -> external:sqlite3.connect`, `systems/long_term_memory/pipeline/acquisition.py:162 -> external:sqlite3.Cursor.execute`, `systems/long_term_memory/pipeline/acquisition.py:173 -> systems/long_term_memory/pipeline/acquisition.py:Stage4_CanonicalNormalizer._ensure_aliases_loaded`, `systems/long_term_memory/pipeline/acquisition.py:293 -> models/knowledge_rep.py:ConfidenceVector`, `systems/long_term_memory/pipeline/acquisition.py:331 -> models/knowledge_rep.py:ConfidenceVector`, `systems/long_term_memory/pipeline/acquisition.py:332 -> models/knowledge_rep.py:BeliefNode`, `systems/long_term_memory/pipeline/acquisition.py:334 -> models/knowledge_rep.py:TruthMetadata`, `systems/long_term_memory/pipeline/acquisition.py:441 -> systems/long_term_memory/pipeline/acquisition.py:Stage1_ObservationExtractor.extract`.

```mermaid
flowchart LR
  nKnowledgeInputSource["KnowledgeInputSource (L38-45)"]
  nAcquisitionInput["AcquisitionInput (L53-59)"]
  nAcquisitionResult["AcquisitionResult (L63-70)"]
  nStage1_ObservationExtractor["Stage1_ObservationExtractor (L77-95)"]
  nStage2_InferenceEngine["Stage2_InferenceEngine (L98-123)"]
  nStage3_KnowledgeExtractor["Stage3_KnowledgeExtractor (L126-141)"]
  nStage4_CanonicalNormalizer["Stage4_CanonicalNormalizer (L144-177)"]
  nStage5_DeduplicationEngine["Stage5_DeduplicationEngine (L180-191)"]
  nStage6_ConflictDetectionEngine["Stage6_ConflictDetectionEngine (L194-209)"]
  nStage7_RelevantMemoryRecall["Stage7_RelevantMemoryRecall (L212-229)"]
  nStage8_ReasoningValidationGate["Stage8_ReasoningValidationGate (L232-247)"]
  nStage9_UtilityFilter["Stage9_UtilityFilter (L250-271)"]
  nStage10_CompositeConfidenceAssignment["Stage10_CompositeConfidenceAssignment (L274-300)"]
  nStage11_MonotonicVersioning["Stage11_MonotonicVersioning (L303-314)"]
  nStage4_CanonicalNormalizer__ensure_aliases_loaded -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nStage4_CanonicalNormalizer__ensure_aliases_loaded -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nStage4_CanonicalNormalizer_normalize -->|"_ensure_aliases_loaded"| t_nStage4_CanonicalNormalizerStage4_CanonicalNormalizer__ensure["Stage4_CanonicalNormalizer._ensure_aliases_loaded @systems/long_term_memory/pipeline/acquisition.py"]
  nStage10_CompositeConfidenceAssignment_assign -->|"ConfidenceVector"| t_nConfidenceVectorConfidenceVector["ConfidenceVector @models/knowledge_rep.py"]
  nStage12_LTMStoreAndEvidenceLinker_store -->|"ConfidenceVector"| t_nConfidenceVectorConfidenceVector["ConfidenceVector @models/knowledge_rep.py"]
  nStage12_LTMStoreAndEvidenceLinker_store -->|"BeliefNode"| t_nBeliefNodeBeliefNode["BeliefNode @models/knowledge_rep.py"]
  nStage12_LTMStoreAndEvidenceLinker_store -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"extract"| t_nStage1_ObservationExtractorStage1_ObservationExtractor_extra["Stage1_ObservationExtractor.extract @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"infer"| t_nStage2_InferenceEngineStage2_InferenceEngine_infer["Stage2_InferenceEngine.infer @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"extract"| t_nStage3_KnowledgeExtractorStage3_KnowledgeExtractor_extract["Stage3_KnowledgeExtractor.extract @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"normalize"| t_nStage4_CanonicalNormalizerStage4_CanonicalNormalizer_normali["Stage4_CanonicalNormalizer.normalize @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"deduplicate"| t_nStage5_DeduplicationEngineStage5_DeduplicationEngine_dedupli["Stage5_DeduplicationEngine.deduplicate @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"detect"| t_nStage6_ConflictDetectionEngineStage6_ConflictDetectionEngine["Stage6_ConflictDetectionEngine.detect @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"recall"| t_nStage7_RelevantMemoryRecallStage7_RelevantMemoryRecall_recal["Stage7_RelevantMemoryRecall.recall @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"validate"| t_nStage8_ReasoningValidationGateStage8_ReasoningValidationGate["Stage8_ReasoningValidationGate.validate @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"filter"| t_nStage9_UtilityFilterStage9_UtilityFilter_filter["Stage9_UtilityFilter.filter @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"assign"| t_nStage10_CompositeConfidenceAssignmentStage10_CompositeConfid["Stage10_CompositeConfidenceAssignment.assign @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"version"| t_nStage11_MonotonicVersioningStage11_MonotonicVersioning_versi["Stage11_MonotonicVersioning.version @systems/long_term_memory/pipeline/acquisition.py"]
  nKnowledgeAcquisitionPipeline_process -.->|"store"| t_nStage12_LTMStoreAndEvidenceLinkerStage12_LTMStoreAndEvidence["Stage12_LTMStoreAndEvidenceLinker.store @systems/long_term_memory/pipeline/acquisition.py"]
  i_nStage4_CanonicalNormalizer_normalizesystems_long_term_memory["Stage4_CanonicalNormalizer.normalize"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
  i_nKnowledgeAcquisitionPipeline_processsystems_long_term_memory["KnowledgeAcquisitionPipeline.process"] --> nsystems_long_term_memory_pipeline_acquisition_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Stage4_CanonicalNormalizer._ensure_aliases_loaded` L161 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `Stage4_CanonicalNormalizer._ensure_aliases_loaded` L162 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `Stage4_CanonicalNormalizer.normalize` L173 -> `Stage4_CanonicalNormalizer._ensure_aliases_loaded` [CALL/LIVE_WIRED]
1. `Stage10_CompositeConfidenceAssignment.assign` L293 -> `ConfidenceVector` [CALL/LIVE_WIRED]
1. `Stage12_LTMStoreAndEvidenceLinker.store` L331 -> `ConfidenceVector` [CALL/LIVE_WIRED]
1. `Stage12_LTMStoreAndEvidenceLinker.store` L332 -> `BeliefNode` [CALL/LIVE_WIRED]
1. `Stage12_LTMStoreAndEvidenceLinker.store` L334 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `KnowledgeAcquisitionPipeline.process` L441 -> `Stage1_ObservationExtractor.extract` [CALL/CONDITIONAL]
1. `KnowledgeAcquisitionPipeline.process` L445 -> `Stage2_InferenceEngine.infer` [CALL/CONDITIONAL]
1. `KnowledgeAcquisitionPipeline.process` L449 -> `Stage3_KnowledgeExtractor.extract` [CALL/CONDITIONAL]
1. `KnowledgeAcquisitionPipeline.process` L453 -> `Stage4_CanonicalNormalizer.normalize` [CALL/CONDITIONAL]
1. `KnowledgeAcquisitionPipeline.process` L457 -> `Stage5_DeduplicationEngine.deduplicate` [CALL/CONDITIONAL]
1. `KnowledgeAcquisitionPipeline.process` L461 -> `Stage6_ConflictDetectionEngine.detect` [CALL/CONDITIONAL]
1. `KnowledgeAcquisitionPipeline.process` L466 -> `Stage7_RelevantMemoryRecall.recall` [CALL/CONDITIONAL]

Error path: 4 handler(s) degrade silently (lines 169, 358, 501)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *systems/long_term_memory/pipeline/acquisition.py  15-Stage Master Knowledge Acquisition Pipeline for Universe #1 Brain.  Architectural Authority:     - Nothing enters Long-Term Memory without passing *.
- [INFERRED] Class-level contract: *Raw input package entering the pipeline.*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 19 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/long_term_memory/pipeline/acquisition.py:169, 358, 501 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x1** at systems/long_term_memory/pipeline/acquisition.py:263 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SILENT_EXCEPT_PASS x1** at systems/long_term_memory/pipeline/acquisition.py:169 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 169,358,501); SQLITE_HANDLE(x2 @ 159,161); DEFAULT_ZERO(x1 @ 263); SILENT_EXCEPT_PASS(x1 @ 169).
- Dead callables in this file: `Stage13_SleepQueueAccumulator.enqueue` L380, `Stage13_SleepQueueAccumulator.drain` L386, `Stage13_SleepQueueAccumulator.queue_depth` L393, `KnowledgeAcquisitionPipeline.process` L435.
- 12 conditional wire(s) fire only under feature/config guards: Stage1_ObservationExtractor.extract, Stage2_InferenceEngine.infer, Stage3_KnowledgeExtractor.extract, Stage4_CanonicalNormalizer.normalize, Stage5_DeduplicationEngine.deduplicate.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/pipeline/policy.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/pipeline/policy.py:1-28` (verified length 28 lines, 1539 bytes).
- Classes: `RetrievalRankingPolicy` L4-28 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/pipeline/retrieval.py` x1 (e.g. `RetrievalRankingPolicy`); `systems/long_term_memory/system.py` x1 (e.g. `RetrievalRankingPolicy`).

```mermaid
flowchart LR
  nRetrievalRankingPolicy["RetrievalRankingPolicy (L4-28)"]
  i_nRetrievalPipeline___init__systems_long_term_memory_pipeline_["RetrievalPipeline.__init__"] --> nsystems_long_term_memory_pipeline_policy_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_pipeline_policy_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Configuration policy defining coefficients for multidimensional retrieval ranking. Constraints: Sum of all weights must equal exactly 1.0*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/long_term_memory/pipeline/retrieval.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/pipeline/retrieval.py:1-256` (verified length 256 lines, 10892 bytes).
- Classes: `RetrievalPipeline` L23-255 (bases: object, 5 methods).
- Owned state: instance attributes `RetrievalPipeline.persistence` L40, `RetrievalPipeline.embedding_provider` L41, `RetrievalPipeline.vector_idx` L42, `RetrievalPipeline.graph_idx` L43, `RetrievalPipeline.temporal_idx` L44, `RetrievalPipeline.keyword_idx` L45, `RetrievalPipeline.identity_idx` L46, `RetrievalPipeline.goal_idx` L47, `RetrievalPipeline.policy` L48, `RetrievalPipeline.executor` L49, `RetrievalPipeline._is_shutdown` L50
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x7 (e.g. `RetrievalPipeline.__init__`); `systems/long_term_memory/pipeline/retrieval.py` x2 (e.g. `RetrievalPipeline._calculate_rank_score`).

Outgoing callees/channels: `CALL MemoryResult` x3; `CALL EpistemicQueryResponse` x2; `CALL RetrievalRankingPolicy` x1; `CALL RetrievalContext` x1; `CALL IEmbeddingProvider.get_embedding` x1; `CALL IPersistenceEngine.fetch_nodes` x1; `CALL RetrievalPipeline._calculate_rank_score` x1; `CALL GraphIndex.get_neighbors` x1; `CALL RetrievalPipeline.execute_retrieval` x1.

Evidence lines: `systems/long_term_memory/pipeline/retrieval.py:38 -> systems/long_term_memory/pipeline/policy.py:RetrievalRankingPolicy`, `systems/long_term_memory/pipeline/retrieval.py:59 -> models/cycle_models.py:MemoryResult`, `systems/long_term_memory/pipeline/retrieval.py:60 -> models/cycle_models.py:RetrievalContext`, `systems/long_term_memory/pipeline/retrieval.py:61 -> systems/long_term_memory/store/base.py:IEmbeddingProvider.get_embedding`, `systems/long_term_memory/pipeline/retrieval.py:99 -> models/cycle_models.py:MemoryResult`, `systems/long_term_memory/pipeline/retrieval.py:102 -> systems/long_term_memory/store/base.py:IPersistenceEngine.fetch_nodes`, `systems/long_term_memory/pipeline/retrieval.py:111 -> systems/long_term_memory/pipeline/retrieval.py:RetrievalPipeline._calculate_rank_score`, `systems/long_term_memory/pipeline/retrieval.py:120 -> models/cycle_models.py:MemoryResult`.

```mermaid
flowchart LR
  nRetrievalPipeline["RetrievalPipeline (L23-255)"]
  nRetrievalPipeline___init__ -->|"RetrievalRankingPolicy"| t_nRetrievalRankingPolicyRetrievalRankingPolicy["RetrievalRankingPolicy @systems/long_term_memory/pipeline/policy.py"]
  nRetrievalPipeline_execute_retrieval -->|"MemoryResult"| t_nMemoryResultMemoryResult["MemoryResult @models/cycle_models.py"]
  nRetrievalPipeline_execute_retrieval -->|"RetrievalContext"| t_nRetrievalContextRetrievalContext["RetrievalContext @models/cycle_models.py"]
  nRetrievalPipeline_execute_retrieval -->|"get_embedding"| t_nIEmbeddingProviderIEmbeddingProvider_get_embedding["IEmbeddingProvider.get_embedding @systems/long_term_memory/store/base.py"]
  nRetrievalPipeline_execute_retrieval -->|"fetch_nodes"| t_nIPersistenceEngineIPersistenceEngine_fetch_nodes["IPersistenceEngine.fetch_nodes @systems/long_term_memory/store/base.py"]
  nRetrievalPipeline_execute_retrieval -->|"_calculate_rank_score"| t_nRetrievalPipelineRetrievalPipeline__calculate_rank_score["RetrievalPipeline._calculate_rank_score @systems/long_term_memory/pipeline/retrieval.py"]
  nRetrievalPipeline__calculate_rank_score -->|"get_neighbors"| t_nGraphIndexGraphIndex_get_neighbors["GraphIndex.get_neighbors @systems/long_term_memory/index/graph_index.py"]
  nRetrievalPipeline_evaluate_epistemic_query -->|"execute_retrieval"| t_nRetrievalPipelineRetrievalPipeline_execute_retrieval["RetrievalPipeline.execute_retrieval @systems/long_term_memory/pipeline/retrieval.py"]
  nRetrievalPipeline_evaluate_epistemic_query -->|"EpistemicQueryResponse"| t_nEpistemicQueryResponseEpistemicQueryResponse["EpistemicQueryResponse @models/knowledge_rep.py"]
  i_nRetrievalPipeline_execute_retrievalsystems_long_term_memory_["RetrievalPipeline.execute_retrieval"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nRetrievalPipeline_evaluate_epistemic_querysystems_long_term_["RetrievalPipeline.evaluate_epistemic_query"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem_retrievesystems_long_term_memory_system["LongTermMemorySystem.retrieve"] --> nsystems_long_term_memory_pipeline_retrieval_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_pipeline_retrieval_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RetrievalPipeline.__init__` L38 -> `RetrievalRankingPolicy` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L59 -> `MemoryResult` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L60 -> `RetrievalContext` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L61 -> `IEmbeddingProvider.get_embedding` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L99 -> `MemoryResult` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L102 -> `IPersistenceEngine.fetch_nodes` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L111 -> `RetrievalPipeline._calculate_rank_score` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.execute_retrieval` L120 -> `MemoryResult` [CALL/LIVE_WIRED]
1. `RetrievalPipeline._calculate_rank_score` L169 -> `GraphIndex.get_neighbors` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.evaluate_epistemic_query` L213 -> `RetrievalPipeline.execute_retrieval` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.evaluate_epistemic_query` L233 -> `EpistemicQueryResponse` [CALL/LIVE_WIRED]
1. `RetrievalPipeline.evaluate_epistemic_query` L241 -> `EpistemicQueryResponse` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Retrieval pipeline coordinating parallel index searches, aggregation,  context-aware ranking, and confidence filtering.*.
- [INFERRED] The file is a systems module wired through 17 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 12 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `RetrievalPipeline.evaluate_epistemic_query` L207.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/pipeline/storage.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/pipeline/storage.py:1-197` (verified length 197 lines, 9564 bytes).
- Classes: `StoragePipeline` L19-197 (bases: object, 3 methods).
- Owned state: instance attributes `StoragePipeline.persistence` L34, `StoragePipeline.vector_idx` L35, `StoragePipeline.graph_idx` L36, `StoragePipeline.temporal_idx` L37, `StoragePipeline.keyword_idx` L38, `StoragePipeline.identity_idx` L39, `StoragePipeline.goal_idx` L40
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 22.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x5 (e.g. `StoragePipeline.__init__`); `systems/long_term_memory/pipeline/storage.py` x1 (e.g. `StoragePipeline.validate_node`).

Outgoing callees/channels: `CALL ValidationError` x5; `CALL TruthMetadata` x2; `CALL IPersistenceEngine.save_nodes` x2; `CALL StoragePipeline.validate_node` x1; `CALL IPersistenceEngine.begin_transaction` x1; `CALL IPersistenceEngine.fetch_nodes` x1; `CALL RelationNode` x1; `CALL VectorIndex.add` x1; `CALL GraphIndex.add` x1; `CALL TemporalIndex.add` x1; `CALL KeywordIndex.add` x1; `CALL IdentityIndex.add` x1.

Evidence lines: `systems/long_term_memory/pipeline/storage.py:45 -> systems/long_term_memory/exceptions.py:ValidationError`, `systems/long_term_memory/pipeline/storage.py:47 -> systems/long_term_memory/exceptions.py:ValidationError`, `systems/long_term_memory/pipeline/storage.py:49 -> systems/long_term_memory/exceptions.py:ValidationError`, `systems/long_term_memory/pipeline/storage.py:53 -> systems/long_term_memory/exceptions.py:ValidationError`, `systems/long_term_memory/pipeline/storage.py:57 -> systems/long_term_memory/exceptions.py:ValidationError`, `systems/long_term_memory/pipeline/storage.py:65 -> systems/long_term_memory/pipeline/storage.py:StoragePipeline.validate_node`, `systems/long_term_memory/pipeline/storage.py:79 -> systems/long_term_memory/store/base.py:IPersistenceEngine.begin_transaction`, `systems/long_term_memory/pipeline/storage.py:87 -> systems/long_term_memory/store/base.py:IPersistenceEngine.fetch_nodes`.

```mermaid
flowchart LR
  nStoragePipeline["StoragePipeline (L19-197)"]
  nStoragePipeline_validate_node -->|"ValidationError"| t_nValidationErrorValidationError["ValidationError @systems/long_term_memory/exceptions.py"]
  nStoragePipeline_process_write -->|"validate_node"| t_nStoragePipelineStoragePipeline_validate_node["StoragePipeline.validate_node @systems/long_term_memory/pipeline/storage.py"]
  nStoragePipeline_process_write -->|"begin_transaction"| t_nIPersistenceEngineIPersistenceEngine_begin_transaction["IPersistenceEngine.begin_transaction @systems/long_term_memory/store/base.py"]
  nStoragePipeline_process_write -.->|"fetch_nodes"| t_nIPersistenceEngineIPersistenceEngine_fetch_nodes["IPersistenceEngine.fetch_nodes @systems/long_term_memory/store/base.py"]
  nStoragePipeline_process_write -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nStoragePipeline_process_write -.->|"save_nodes"| t_nIPersistenceEngineIPersistenceEngine_save_nodes["IPersistenceEngine.save_nodes @systems/long_term_memory/store/base.py"]
  nStoragePipeline_process_write -.->|"RelationNode"| t_nRelationNodeRelationNode["RelationNode @models/knowledge_rep.py"]
  nStoragePipeline_process_write -.->|"add"| t_nVectorIndexVectorIndex_add["VectorIndex.add @systems/long_term_memory/index/vector_index.py"]
  nStoragePipeline_process_write -.->|"add"| t_nGraphIndexGraphIndex_add["GraphIndex.add @systems/long_term_memory/index/graph_index.py"]
  nStoragePipeline_process_write -.->|"add"| t_nTemporalIndexTemporalIndex_add["TemporalIndex.add @systems/long_term_memory/index/temporal_index.py"]
  nStoragePipeline_process_write -.->|"add"| t_nKeywordIndexKeywordIndex_add["KeywordIndex.add @systems/long_term_memory/index/keyword_index.py"]
  nStoragePipeline_process_write -.->|"add"| t_nIdentityIndexIdentityIndex_add["IdentityIndex.add @systems/long_term_memory/index/identity_index.py"]
  nStoragePipeline_process_write -.->|"add"| t_nGoalIndexGoalIndex_add["GoalIndex.add @systems/long_term_memory/index/goal_index.py"]
  nStoragePipeline_process_write -.->|"commit_transaction"| t_nIPersistenceEngineIPersistenceEngine_commit_transaction["IPersistenceEngine.commit_transaction @systems/long_term_memory/store/base.py"]
  nStoragePipeline_process_write -.->|"rollback_transaction"| t_nIPersistenceEngineIPersistenceEngine_rollback_transaction["IPersistenceEngine.rollback_transaction @systems/long_term_memory/store/base.py"]
  nStoragePipeline_process_write -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_pipeline_storage_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_pipeline_storage_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_pipeline_storage_py
  i_nLongTermMemorySystem_storesystems_long_term_memory_system_py["LongTermMemorySystem.store"] --> nsystems_long_term_memory_pipeline_storage_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_pipeline_storage_py
  i_nLongTermMemorySystem__verify_write_pathsystems_long_term_mem["LongTermMemorySystem._verify_write_path"] --> nsystems_long_term_memory_pipeline_storage_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `StoragePipeline.validate_node` L45 -> `ValidationError` [CALL/LIVE_WIRED]
1. `StoragePipeline.validate_node` L47 -> `ValidationError` [CALL/LIVE_WIRED]
1. `StoragePipeline.validate_node` L49 -> `ValidationError` [CALL/LIVE_WIRED]
1. `StoragePipeline.validate_node` L53 -> `ValidationError` [CALL/LIVE_WIRED]
1. `StoragePipeline.validate_node` L57 -> `ValidationError` [CALL/LIVE_WIRED]
1. `StoragePipeline.process_write` L65 -> `StoragePipeline.validate_node` [CALL/LIVE_WIRED]
1. `StoragePipeline.process_write` L79 -> `IPersistenceEngine.begin_transaction` [CALL/LIVE_WIRED]
1. `StoragePipeline.process_write` L87 -> `IPersistenceEngine.fetch_nodes` [CALL/CONDITIONAL]
1. `StoragePipeline.process_write` L102 -> `TruthMetadata` [CALL/CONDITIONAL]
1. `StoragePipeline.process_write` L109 -> `IPersistenceEngine.save_nodes` [CALL/CONDITIONAL]
1. `StoragePipeline.process_write` L116 -> `RelationNode` [CALL/CONDITIONAL]
1. `StoragePipeline.process_write` L122 -> `TruthMetadata` [CALL/CONDITIONAL]
1. `StoragePipeline.process_write` L148 -> `IPersistenceEngine.save_nodes` [CALL/CONDITIONAL]
1. `StoragePipeline.process_write` L151 -> `VectorIndex.add` [CALL/CONDITIONAL]

Error path: 4 handler(s) degrade silently (lines 165, 168, 173)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Storage pipeline managing validation, classification, deduplication,  versioning, physical database write, and atomic index synchronizations.*.
- [INFERRED] The file is a systems module wired through 16 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 22 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/long_term_memory/pipeline/storage.py:168, 165, 173 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/long_term_memory/pipeline/storage.py:165 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 168,165,173); SILENT_EXCEPT_PASS(x1 @ 165).
- 15 conditional wire(s) fire only under feature/config guards: IPersistenceEngine.fetch_nodes, TruthMetadata, IPersistenceEngine.save_nodes, RelationNode, TruthMetadata.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/long_term_memory/queue/consolidation_queue.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/queue/consolidation_queue.py:1-153` (verified length 153 lines, 5353 bytes).
- Classes: `JobStateEnum` L14-23 (bases: Enum, 0 methods); `ConsolidationJob` L27-38 (bases: object, 0 methods); `QueueStateEnum` L41-47 (bases: Enum, 0 methods); `ConsolidationQueue` L50-153 (bases: object, 11 methods).
- Owned state: instance attributes `ConsolidationQueue._lock` L57, `ConsolidationQueue.jobs` L58, `ConsolidationQueue.state` L59, `ConsolidationQueue.commit_threshold` L60
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x11 (e.g. `ConsolidationQueue.__init__`); `systems/long_term_memory/queue/consolidation_queue.py` x1 (e.g. `ConsolidationQueue.enqueue_job`).

Outgoing callees/channels: `CALL ConsolidationQueue.enqueue_job` x1.

Evidence lines: `systems/long_term_memory/queue/consolidation_queue.py:92 -> systems/long_term_memory/queue/consolidation_queue.py:ConsolidationQueue.enqueue_job`.

```mermaid
flowchart LR
  nJobStateEnum["JobStateEnum (L14-23)"]
  nConsolidationJob["ConsolidationJob (L27-38)"]
  nQueueStateEnum["QueueStateEnum (L41-47)"]
  nConsolidationQueue["ConsolidationQueue (L50-153)"]
  nConsolidationQueue_enqueue -->|"enqueue_job"| t_nConsolidationQueueConsolidationQueue_enqueue_job["ConsolidationQueue.enqueue_job @systems/long_term_memory/queue/consolidation_queue.py"]
  i_nConsolidationQueue_enqueuesystems_long_term_memory_queue_con["ConsolidationQueue.enqueue"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_storesystems_long_term_memory_system_py["LongTermMemorySystem.store"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_storesystems_long_term_memory_system_py["LongTermMemorySystem.store"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_storesystems_long_term_memory_system_py["LongTermMemorySystem.store"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_storesystems_long_term_memory_system_py["LongTermMemorySystem.store"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_queue_consolidation_queue_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_queue_consolidation_queue_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConsolidationQueue.enqueue` L92 -> `ConsolidationQueue.enqueue_job` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Enterprise Consolidation Job DTO with Transaction ID and State Machine tracking.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConsolidationQueue.start_next_job` L100, `ConsolidationQueue.items` L112, `ConsolidationQueue.mark_job_state` L126, `ConsolidationQueue.remove_job` L142.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/store/base.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/store/base.py:1-125` (verified length 125 lines, 3278 bytes).
- Classes: `IEmbeddingProvider` L6-15 (bases: ABC, 1 methods); `IPersistenceEngine` L17-77 (bases: ABC, 8 methods); `IBaseStore` L79-105 (bases: ABC, 4 methods); `IMemoryIndex` L107-124 (bases: ABC, 3 methods).
- Owned state: instance attributes `IBaseStore.engine` L84
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/pipeline/storage.py` x6 (e.g. `IPersistenceEngine.begin_transaction`); `systems/long_term_memory/system.py` x6 (e.g. `IPersistenceEngine.initialize_connection`); `systems/long_term_memory/pipeline/retrieval.py` x2 (e.g. `IEmbeddingProvider.get_embedding`); `systems/long_term_memory/index/vector_index.py` x1 (e.g. `IEmbeddingProvider.get_embedding`).

```mermaid
flowchart LR
  nIEmbeddingProvider["IEmbeddingProvider (L6-15)"]
  nIPersistenceEngine["IPersistenceEngine (L17-77)"]
  nIBaseStore["IBaseStore (L79-105)"]
  nIMemoryIndex["IMemoryIndex (L107-124)"]
  i_nVectorIndex_addsystems_long_term_memory_index_vector_index_p["VectorIndex.add"] --> nsystems_long_term_memory_store_base_py
  i_nRetrievalPipeline_execute_retrievalsystems_long_term_memory_["RetrievalPipeline.execute_retrieval"] --> nsystems_long_term_memory_store_base_py
  i_nRetrievalPipeline_execute_retrievalsystems_long_term_memory_["RetrievalPipeline.execute_retrieval"] --> nsystems_long_term_memory_store_base_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_store_base_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_store_base_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_store_base_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_store_base_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_store_base_py
  i_nStoragePipeline_process_writesystems_long_term_memory_pipeli["StoragePipeline.process_write"] --> nsystems_long_term_memory_store_base_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_store_base_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_store_base_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_store_base_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Interface for generating semantic vector embeddings.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/long_term_memory/store/embedding.py`

### Q1. WHAT IS IT?

Module docstring: *Embedding Providers for Cognitive Brain Engine Long-Term Memory System.  Provider Hierarchy (SmartEmbeddingProvider auto-selects):   1. GeminiEmbeddingProvider   — Gemini gemini-embedding-001 API (768*

- Path: `systems/long_term_memory/store/embedding.py:1-810` (verified length 810 lines, 38064 bytes).
- Classes: `_EmbeddingLRUCache` L37-66 (bases: object, 5 methods); `HashEmbeddingProvider` L72-103 (bases: IEmbeddingProvider, 2 methods); `TFIDFEmbeddingProvider` L126-312 (bases: IEmbeddingProvider, 11 methods); `GeminiEmbeddingProvider` L318-461 (bases: IEmbeddingProvider, 4 methods); `LocalJinaEmbeddingProvider` L467-602 (bases: IEmbeddingProvider, 6 methods); `SmartEmbeddingProvider` L608-803 (bases: IEmbeddingProvider, 7 methods).
- Owned state: instance attributes `_EmbeddingLRUCache._max_size` L39, `_EmbeddingLRUCache._cache` L40, `_EmbeddingLRUCache._lock` L41, `HashEmbeddingProvider.dimension` L82, `TFIDFEmbeddingProvider.dimension` L152, `TFIDFEmbeddingProvider._random_seed` L153, `TFIDFEmbeddingProvider._vocab` L154, `TFIDFEmbeddingProvider._df` L155, `TFIDFEmbeddingProvider._corpus_count` L156, `TFIDFEmbeddingProvider._corpus` L157, `TFIDFEmbeddingProvider._projection` L158, `TFIDFEmbeddingProvider._lock` L159 (+18 more)
- Concurrency evidence: none detected
- In-edges: 27, out-edges: 28.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/store/embedding.py` x25 (e.g. `TFIDFEmbeddingProvider._idf`); `systems/long_term_memory/system.py` x2 (e.g. `SmartEmbeddingProvider.__init__`).

Outgoing callees/channels: `CALL _EmbeddingLRUCache.put` x3; `CALL CanonicalModelRegistry.get_instance` x3; `CALL _EmbeddingLRUCache.__init__` x2; `CALL _EmbeddingLRUCache.get` x2; `CALL _EmbeddingLRUCache.clear` x2; `CALL TFIDFEmbeddingProvider._idf` x1; `CALL TFIDFEmbeddingProvider._get_projection` x1; `CALL TFIDFEmbeddingProvider._tokenize` x1; `CALL TFIDFEmbeddingProvider._update_vocab_and_idf` x1; `CALL TFIDFEmbeddingProvider._tfidf_vector` x1; `CALL TFIDFEmbeddingProvider._project` x1; `CALL TFIDFEmbeddingProvider._cosine_normalize` x1.

Evidence lines: `systems/long_term_memory/store/embedding.py:245 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._idf`, `systems/long_term_memory/store/embedding.py:251 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._get_projection`, `systems/long_term_memory/store/embedding.py:283 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._tokenize`, `systems/long_term_memory/store/embedding.py:288 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._update_vocab_and_idf`, `systems/long_term_memory/store/embedding.py:295 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._tfidf_vector`, `systems/long_term_memory/store/embedding.py:300 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._project`, `systems/long_term_memory/store/embedding.py:301 -> systems/long_term_memory/store/embedding.py:TFIDFEmbeddingProvider._cosine_normalize`, `systems/long_term_memory/store/embedding.py:367 -> systems/long_term_memory/store/embedding.py:_EmbeddingLRUCache.__init__`.

```mermaid
flowchart LR
  n_EmbeddingLRUCache["_EmbeddingLRUCache (L37-66)"]
  nHashEmbeddingProvider["HashEmbeddingProvider (L72-103)"]
  nTFIDFEmbeddingProvider["TFIDFEmbeddingProvider (L126-312)"]
  nGeminiEmbeddingProvider["GeminiEmbeddingProvider (L318-461)"]
  nLocalJinaEmbeddingProvider["LocalJinaEmbeddingProvider (L467-602)"]
  nSmartEmbeddingProvider["SmartEmbeddingProvider (L608-803)"]
  nTFIDFEmbeddingProvider__tfidf_vector -->|"_idf"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__idf["TFIDFEmbeddingProvider._idf @systems/long_term_memory/store/embedding.py"]
  nTFIDFEmbeddingProvider__project -->|"_get_projection"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__get_projection["TFIDFEmbeddingProvider._get_projection @systems/long_term_memory/store/embedding.py"]
  nTFIDFEmbeddingProvider_get_embedding -->|"_tokenize"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__tokenize["TFIDFEmbeddingProvider._tokenize @systems/long_term_memory/store/embedding.py"]
  nTFIDFEmbeddingProvider_get_embedding -->|"_update_vocab_and_idf"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__update_vocab_a["TFIDFEmbeddingProvider._update_vocab_and_idf @systems/long_term_memory/store/embedding.py"]
  nTFIDFEmbeddingProvider_get_embedding -->|"_tfidf_vector"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__tfidf_vector["TFIDFEmbeddingProvider._tfidf_vector @systems/long_term_memory/store/embedding.py"]
  nTFIDFEmbeddingProvider_get_embedding -->|"_project"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__project["TFIDFEmbeddingProvider._project @systems/long_term_memory/store/embedding.py"]
  nTFIDFEmbeddingProvider_get_embedding -->|"_cosine_normalize"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider__cosine_normali["TFIDFEmbeddingProvider._cosine_normalize @systems/long_term_memory/store/embedding.py"]
  nGeminiEmbeddingProvider___init__ -->|"__init__"| t_n_EmbeddingLRUCache_EmbeddingLRUCache___init__["_EmbeddingLRUCache.__init__ @systems/long_term_memory/store/embedding.py"]
  nGeminiEmbeddingProvider_get_embedding -->|"get"| t_n_EmbeddingLRUCache_EmbeddingLRUCache_get["_EmbeddingLRUCache.get @systems/long_term_memory/store/embedding.py"]
  nGeminiEmbeddingProvider_get_embedding -.->|"put"| t_n_EmbeddingLRUCache_EmbeddingLRUCache_put["_EmbeddingLRUCache.put @systems/long_term_memory/store/embedding.py"]
  nGeminiEmbeddingProvider_clear_cache -->|"clear"| t_n_EmbeddingLRUCache_EmbeddingLRUCache_clear["_EmbeddingLRUCache.clear @systems/long_term_memory/store/embedding.py"]
  nLocalJinaEmbeddingProvider___init__ -->|"__init__"| t_n_EmbeddingLRUCache_EmbeddingLRUCache___init__["_EmbeddingLRUCache.__init__ @systems/long_term_memory/store/embedding.py"]
  nLocalJinaEmbeddingProvider___init__ -->|"_init_local_engine"| t_nLocalJinaEmbeddingProviderLocalJinaEmbeddingProvider__init_l["LocalJinaEmbeddingProvider._init_local_engine @systems/long_term_memory/store/embedding.py"]
  nLocalJinaEmbeddingProvider__init_local_engine -.->|"get_instance"| t_nCanonicalModelRegistryCanonicalModelRegistry_get_instance["CanonicalModelRegistry.get_instance @models/model_registry.py"]
  nLocalJinaEmbeddingProvider_get_embedding -->|"get"| t_n_EmbeddingLRUCache_EmbeddingLRUCache_get["_EmbeddingLRUCache.get @systems/long_term_memory/store/embedding.py"]
  nLocalJinaEmbeddingProvider_get_embedding -.->|"put"| t_n_EmbeddingLRUCache_EmbeddingLRUCache_put["_EmbeddingLRUCache.put @systems/long_term_memory/store/embedding.py"]
  nLocalJinaEmbeddingProvider_get_embedding -.->|"get_instance"| t_nCanonicalModelRegistryCanonicalModelRegistry_get_instance["CanonicalModelRegistry.get_instance @models/model_registry.py"]
  nLocalJinaEmbeddingProvider_clear_cache -->|"clear"| t_n_EmbeddingLRUCache_EmbeddingLRUCache_clear["_EmbeddingLRUCache.clear @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider___init__ -->|"__init__"| t_nHashEmbeddingProviderHashEmbeddingProvider___init__["HashEmbeddingProvider.__init__ @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider___init__ -->|"__init__"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider___init__["TFIDFEmbeddingProvider.__init__ @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider___init__ -->|"__init__"| t_nLocalJinaEmbeddingProviderLocalJinaEmbeddingProvider___init_["LocalJinaEmbeddingProvider.__init__ @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider___init__ -.->|"_init_gemini_provider"| t_nSmartEmbeddingProviderSmartEmbeddingProvider__init_gemini_pr["SmartEmbeddingProvider._init_gemini_provider @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider__init_gemini_provider -.->|"__init__"| t_nGeminiEmbeddingProviderGeminiEmbeddingProvider___init__["GeminiEmbeddingProvider.__init__ @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider_get_embedding -.->|"get_embedding"| t_nLocalJinaEmbeddingProviderLocalJinaEmbeddingProvider_get_emb["LocalJinaEmbeddingProvider.get_embedding @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider_get_embedding -.->|"get_embedding"| t_nTFIDFEmbeddingProviderTFIDFEmbeddingProvider_get_embedding["TFIDFEmbeddingProvider.get_embedding @systems/long_term_memory/store/embedding.py"]
  nSmartEmbeddingProvider_get_embedding -->|"get_embedding"| t_nHashEmbeddingProviderHashEmbeddingProvider_get_embedding["HashEmbeddingProvider.get_embedding @systems/long_term_memory/store/embedding.py"]
  i_nTFIDFEmbeddingProvider__tfidf_vectorsystems_long_term_memory["TFIDFEmbeddingProvider._tfidf_vector"] --> nsystems_long_term_memory_store_embedding_py
  i_nTFIDFEmbeddingProvider__projectsystems_long_term_memory_stor["TFIDFEmbeddingProvider._project"] --> nsystems_long_term_memory_store_embedding_py
  i_nTFIDFEmbeddingProvider_get_embeddingsystems_long_term_memory["TFIDFEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nTFIDFEmbeddingProvider_get_embeddingsystems_long_term_memory["TFIDFEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nTFIDFEmbeddingProvider_get_embeddingsystems_long_term_memory["TFIDFEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nTFIDFEmbeddingProvider_get_embeddingsystems_long_term_memory["TFIDFEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nTFIDFEmbeddingProvider_get_embeddingsystems_long_term_memory["TFIDFEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nGeminiEmbeddingProvider___init__systems_long_term_memory_sto["GeminiEmbeddingProvider.__init__"] --> nsystems_long_term_memory_store_embedding_py
  i_nGeminiEmbeddingProvider_get_embeddingsystems_long_term_memor["GeminiEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nGeminiEmbeddingProvider_get_embeddingsystems_long_term_memor["GeminiEmbeddingProvider.get_embedding"] --> nsystems_long_term_memory_store_embedding_py
  i_nGeminiEmbeddingProvider_clear_cachesystems_long_term_memory_["GeminiEmbeddingProvider.clear_cache"] --> nsystems_long_term_memory_store_embedding_py
  i_nLocalJinaEmbeddingProvider___init__systems_long_term_memory_["LocalJinaEmbeddingProvider.__init__"] --> nsystems_long_term_memory_store_embedding_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TFIDFEmbeddingProvider._tfidf_vector` L245 -> `TFIDFEmbeddingProvider._idf` [CALL/LIVE_WIRED]
1. `TFIDFEmbeddingProvider._project` L251 -> `TFIDFEmbeddingProvider._get_projection` [CALL/LIVE_WIRED]
1. `TFIDFEmbeddingProvider.get_embedding` L283 -> `TFIDFEmbeddingProvider._tokenize` [CALL/LIVE_WIRED]
1. `TFIDFEmbeddingProvider.get_embedding` L288 -> `TFIDFEmbeddingProvider._update_vocab_and_idf` [CALL/LIVE_WIRED]
1. `TFIDFEmbeddingProvider.get_embedding` L295 -> `TFIDFEmbeddingProvider._tfidf_vector` [CALL/LIVE_WIRED]
1. `TFIDFEmbeddingProvider.get_embedding` L300 -> `TFIDFEmbeddingProvider._project` [CALL/LIVE_WIRED]
1. `TFIDFEmbeddingProvider.get_embedding` L301 -> `TFIDFEmbeddingProvider._cosine_normalize` [CALL/LIVE_WIRED]
1. `GeminiEmbeddingProvider.__init__` L367 -> `_EmbeddingLRUCache.__init__` [CALL/LIVE_WIRED]
1. `GeminiEmbeddingProvider.get_embedding` L381 -> `_EmbeddingLRUCache.get` [CALL/LIVE_WIRED]
1. `GeminiEmbeddingProvider.get_embedding` L420 -> `_EmbeddingLRUCache.put` [CALL/CONDITIONAL]
1. `GeminiEmbeddingProvider.clear_cache` L461 -> `_EmbeddingLRUCache.clear` [CALL/LIVE_WIRED]
1. `LocalJinaEmbeddingProvider.__init__` L484 -> `_EmbeddingLRUCache.__init__` [CALL/LIVE_WIRED]
1. `LocalJinaEmbeddingProvider.__init__` L488 -> `LocalJinaEmbeddingProvider._init_local_engine` [CALL/LIVE_WIRED]
1. `LocalJinaEmbeddingProvider._init_local_engine` L500 -> `CanonicalModelRegistry.get_instance` [CALL/CONDITIONAL]

Error path: 24 handler(s) degrade silently (lines 516, 524, 529, 546, 578, 589, 592, 711, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Embedding Providers for Cognitive Brain Engine Long-Term Memory System.  Provider Hierarchy (SmartEmbeddingProvider auto-selects):   1*.
- [INFERRED] Class-level contract: *Deterministic pseudo-vector embeddings using SHA-256 projections. Used ONLY as final offline fallback when both Gemini API and TF-IDF are unavailable.  WARNING: Vectors are NOT semantically meaningful*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 24 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 28 verified out-edge(s) and 27 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x14** at systems/long_term_memory/store/embedding.py:546, 516, 524, 529, 516, 524 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x9** at systems/long_term_memory/store/embedding.py:516, 524, 529, 516, 524, 529 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **RANDOM_SYNTHETIC x1** at systems/long_term_memory/store/embedding.py:223 — generates synthetic values instead of reporting UNKNOWN (05 §3.6 zero mock fallbacks) (05 §3.6 (zero silent mock fallbacks))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/long_term_memory/store/embedding.py:711 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x14 @ 546,516,524,529,516,524,529,592,578,589,711,736,756,801); SILENT_EXCEPT_PASS(x9 @ 516,524,529,516,524,529,578,589,801); MODEL_WEIGHTS(x5 @ 491,510,521,527,565); RANDOM_SYNTHETIC(x1 @ 223); SWALLOWED_RETURN_DEFAULT(x1 @ 711).
- Dead callables in this file: `_EmbeddingLRUCache.size` L64, `TFIDFEmbeddingProvider.vocab_size` L305, `TFIDFEmbeddingProvider.corpus_size` L310, `GeminiEmbeddingProvider.get_embedding` L370, `GeminiEmbeddingProvider.cache_size` L457, `GeminiEmbeddingProvider.clear_cache` L460, `LocalJinaEmbeddingProvider.is_available` L552, `LocalJinaEmbeddingProvider.cache_size` L598, `LocalJinaEmbeddingProvider.clear_cache` L601, `SmartEmbeddingProvider.get_embedding` L715.
- 10 conditional wire(s) fire only under feature/config guards: _EmbeddingLRUCache.put, CanonicalModelRegistry.get_instance, _EmbeddingLRUCache.put, CanonicalModelRegistry.get_instance, _EmbeddingLRUCache.put.

### Q7. CLEAN REDESIGN DISPOSITION

**REPLACE_FROM_FIRST_PRINCIPLES** — the file fabricates values or leaves contract paths unimplemented, so patching it would preserve the deception.


---

## `systems/long_term_memory/store/episodic.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/store/episodic.py:1-31` (verified length 31 lines, 1104 bytes).
- Classes: `EpisodicStore` L6-31 (bases: IBaseStore, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x2 (e.g. `EpisodicStore.__init__`).

```mermaid
flowchart LR
  nEpisodicStore["EpisodicStore (L6-31)"]
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_episodic_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_episodic_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Store responsible for persisting and loading Episodic memory nodes  (EventNode, ExperienceNode).*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `EpisodicStore.write` L14, `EpisodicStore.read` L23, `EpisodicStore.delete` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/store/identity_history.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/store/identity_history.py:1-31` (verified length 31 lines, 1151 bytes).
- Classes: `IdentityHistoryStore` L6-31 (bases: IBaseStore, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x2 (e.g. `IdentityHistoryStore.__init__`).

```mermaid
flowchart LR
  nIdentityHistoryStore["IdentityHistoryStore (L6-31)"]
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_identity_history_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_identity_history_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Store responsible for persisting and loading Identity history and  goal tracking nodes (GoalNode).*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityHistoryStore.write` L14, `IdentityHistoryStore.read` L23, `IdentityHistoryStore.delete` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/store/procedural.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/store/procedural.py:1-31` (verified length 31 lines, 1098 bytes).
- Classes: `ProceduralStore` L6-31 (bases: IBaseStore, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x2 (e.g. `ProceduralStore.__init__`).

```mermaid
flowchart LR
  nProceduralStore["ProceduralStore (L6-31)"]
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_procedural_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_procedural_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Store responsible for persisting and loading Procedural/Skill memory nodes  (PlanNode, SkillNode).*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ProceduralStore.write` L14, `ProceduralStore.read` L23, `ProceduralStore.delete` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/store/semantic.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/store/semantic.py:1-31` (verified length 31 lines, 1152 bytes).
- Classes: `SemanticStore` L6-31 (bases: IBaseStore, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x2 (e.g. `SemanticStore.__init__`).

```mermaid
flowchart LR
  nSemanticStore["SemanticStore (L6-31)"]
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_semantic_py
  i_nLongTermMemorySystem___init__systems_long_term_memory_system["LongTermMemorySystem.__init__"] --> nsystems_long_term_memory_store_semantic_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Store responsible for persisting and loading Semantic memory nodes  (ConceptNode, BeliefNode, RelationNode).*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SemanticStore.write` L14, `SemanticStore.read` L23, `SemanticStore.delete` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/store/sqlite_engine.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/store/sqlite_engine.py:1-525` (verified length 525 lines, 22469 bytes).
- Classes: `ThreadConnectionWrapper` L88-101 (bases: object, 2 methods); `SQLitePersistence` L103-525 (bases: IPersistenceEngine, 15 methods).
- Module functions: `_stringify_keys()` L26, `_json_serialize_default()` L38, `_get_field_types()` L49, `_is_uuid_field()` L68, `_is_list_uuid_field()` L80.
- Owned state: instance attributes `ThreadConnectionWrapper.conn` L90, `ThreadConnectionWrapper.engine_ref` L91, `SQLitePersistence._db_path` L110, `SQLitePersistence._instance_id` L111, `SQLitePersistence._lock` L112, `SQLitePersistence._local` L113, `SQLitePersistence._connections` L114; SQLite handles ['conn = sqlite3.connect(']
- Concurrency evidence: none detected
- In-edges: 28, out-edges: 62.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/store/sqlite_engine.py` x26 (e.g. `SQLitePersistence._is_connection_healthy`); `systems/long_term_memory/system.py` x2 (e.g. `SQLitePersistence.__init__`).

Outgoing callees/channels: `DB_WRITE sqlite3.Cursor.execute` x9; `CALL SQLitePersistence._get_conn` x8; `CALL StorageError` x7; `CALL SQLitePersistence._handle_exception` x7; `DB_READ sqlite3.Cursor.execute` x4; `DB_COMMIT sqlite3.Connection.commit` x4; `CALL TransactionError` x3; `CALL SQLitePersistence._is_connection_healthy` x2; `CALL SQLitePersistence._unregister_connection` x2; `CALL TruthMetadata` x2; `CALL TruthSourceEnum` x2; `CALL TruthStatusEnum` x2.

Evidence lines: `systems/long_term_memory/store/sqlite_engine.py:123 -> external:sqlite3.Cursor.execute`, `systems/long_term_memory/store/sqlite_engine.py:140 -> systems/long_term_memory/store/sqlite_engine.py:SQLitePersistence._is_connection_healthy`, `systems/long_term_memory/store/sqlite_engine.py:141 -> systems/long_term_memory/store/sqlite_engine.py:SQLitePersistence._unregister_connection`, `systems/long_term_memory/store/sqlite_engine.py:154 -> systems/long_term_memory/store/sqlite_engine.py:SQLitePersistence._is_connection_healthy`, `systems/long_term_memory/store/sqlite_engine.py:155 -> systems/long_term_memory/store/sqlite_engine.py:SQLitePersistence._unregister_connection`, `systems/long_term_memory/store/sqlite_engine.py:163 -> external:sqlite3.connect`, `systems/long_term_memory/store/sqlite_engine.py:171 -> external:sqlite3.Cursor.execute`, `systems/long_term_memory/store/sqlite_engine.py:172 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nThreadConnectionWrapper["ThreadConnectionWrapper (L88-101)"]
  nSQLitePersistence["SQLitePersistence (L103-525)"]
  n_stringify_keys(["_stringify_keys() L26"])
  n_json_serialize_default(["_json_serialize_default() L38"])
  n_get_field_types(["_get_field_types() L49"])
  n_is_uuid_field(["_is_uuid_field() L68"])
  n_is_list_uuid_field(["_is_list_uuid_field() L80"])
  nSQLitePersistence__is_connection_healthy -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLitePersistence__handle_exception -->|"_is_connection_healthy"| t_nSQLitePersistenceSQLitePersistence__is_connection_healthy["SQLitePersistence._is_connection_healthy @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence__handle_exception -->|"_unregister_connection"| t_nSQLitePersistenceSQLitePersistence__unregister_connection["SQLitePersistence._unregister_connection @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence__get_conn -->|"_is_connection_healthy"| t_nSQLitePersistenceSQLitePersistence__is_connection_healthy["SQLitePersistence._is_connection_healthy @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence__get_conn -->|"_unregister_connection"| t_nSQLitePersistenceSQLitePersistence__unregister_connection["SQLitePersistence._unregister_connection @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence__get_conn -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nSQLitePersistence__get_conn -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLitePersistence__get_conn -.->|"__init__"| t_nThreadConnectionWrapperThreadConnectionWrapper___init__["ThreadConnectionWrapper.__init__ @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence__get_conn -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_initialize_connection -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_initialize_connection -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_initialize_connection -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLitePersistence_initialize_connection -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLitePersistence_save_nodes -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_save_nodes -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLitePersistence_save_nodes -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLitePersistence_save_nodes -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_save_nodes -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_fetch_nodes -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_nodes -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_nodes -.->|"TruthSourceEnum"| t_nTruthSourceEnumTruthSourceEnum["TruthSourceEnum @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_nodes -.->|"TruthStatusEnum"| t_nTruthStatusEnumTruthStatusEnum["TruthStatusEnum @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_nodes -.->|"_get_field_types"| t_n_get_field_types_get_field_types["_get_field_types @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_nodes -.->|"__init__"| t_nConfidenceVectorConfidenceVector___init__["ConfidenceVector.__init__ @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_nodes -.->|"_is_uuid_field"| t_n_is_uuid_field_is_uuid_field["_is_uuid_field @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_nodes -.->|"_is_list_uuid_field"| t_n_is_list_uuid_field_is_list_uuid_field["_is_list_uuid_field @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_nodes -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_nodes -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_fetch_all_nodes -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"TruthSourceEnum"| t_nTruthSourceEnumTruthSourceEnum["TruthSourceEnum @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"TruthStatusEnum"| t_nTruthStatusEnumTruthStatusEnum["TruthStatusEnum @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"_get_field_types"| t_n_get_field_types_get_field_types["_get_field_types @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"__init__"| t_nConfidenceVectorConfidenceVector___init__["ConfidenceVector.__init__ @models/knowledge_rep.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"_is_uuid_field"| t_n_is_uuid_field_is_uuid_field["_is_uuid_field @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"_is_list_uuid_field"| t_n_is_list_uuid_field_is_list_uuid_field["_is_list_uuid_field @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_fetch_all_nodes -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_delete_nodes -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_delete_nodes -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLitePersistence_delete_nodes -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_delete_nodes -.->|"StorageError"| t_nStorageErrorStorageError["StorageError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_begin_transaction -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_begin_transaction -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_begin_transaction -.->|"TransactionError"| t_nTransactionErrorTransactionError["TransactionError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_commit_transaction -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_commit_transaction -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLitePersistence_commit_transaction -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_commit_transaction -.->|"TransactionError"| t_nTransactionErrorTransactionError["TransactionError @systems/long_term_memory/exceptions.py"]
  nSQLitePersistence_rollback_transaction -->|"_get_conn"| t_nSQLitePersistenceSQLitePersistence__get_conn["SQLitePersistence._get_conn @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_rollback_transaction -.->|"_handle_exception"| t_nSQLitePersistenceSQLitePersistence__handle_exception["SQLitePersistence._handle_exception @systems/long_term_memory/store/sqlite_engine.py"]
  nSQLitePersistence_rollback_transaction -.->|"TransactionError"| t_nTransactionErrorTransactionError["TransactionError @systems/long_term_memory/exceptions.py"]
  i_nSQLitePersistence__handle_exceptionsystems_long_term_memory_["SQLitePersistence._handle_exception"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence__handle_exceptionsystems_long_term_memory_["SQLitePersistence._handle_exception"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence__get_connsystems_long_term_memory_store_sq["SQLitePersistence._get_conn"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence__get_connsystems_long_term_memory_store_sq["SQLitePersistence._get_conn"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence__get_connsystems_long_term_memory_store_sq["SQLitePersistence._get_conn"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_initialize_connectionsystems_long_term_mem["SQLitePersistence.initialize_connection"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_save_nodessystems_long_term_memory_store_s["SQLitePersistence.save_nodes"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_save_nodessystems_long_term_memory_store_s["SQLitePersistence.save_nodes"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_fetch_nodessystems_long_term_memory_store_["SQLitePersistence.fetch_nodes"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_fetch_nodessystems_long_term_memory_store_["SQLitePersistence.fetch_nodes"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_fetch_nodessystems_long_term_memory_store_["SQLitePersistence.fetch_nodes"] --> nsystems_long_term_memory_store_sqlite_engine_py
  i_nSQLitePersistence_fetch_nodessystems_long_term_memory_store_["SQLitePersistence.fetch_nodes"] --> nsystems_long_term_memory_store_sqlite_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SQLitePersistence._is_connection_healthy` L123 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLitePersistence._handle_exception` L140 -> `SQLitePersistence._is_connection_healthy` [CALL/LIVE_WIRED]
1. `SQLitePersistence._handle_exception` L141 -> `SQLitePersistence._unregister_connection` [CALL/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L154 -> `SQLitePersistence._is_connection_healthy` [CALL/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L155 -> `SQLitePersistence._unregister_connection` [CALL/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L163 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L171 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L172 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L173 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLitePersistence._get_conn` L176 -> `ThreadConnectionWrapper.__init__` [CALL/CONDITIONAL]
1. `SQLitePersistence._get_conn` L183 -> `StorageError` [CALL/CONDITIONAL]
1. `SQLitePersistence.initialize_connection` L199 -> `StorageError` [CALL/CONDITIONAL]
1. `SQLitePersistence.initialize_connection` L201 -> `SQLitePersistence._get_conn` [CALL/LIVE_WIRED]
1. `SQLitePersistence.initialize_connection` L205 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]

Error path: 11 handler(s) degrade silently (lines 63, 99, 125, 132, 177, 181, 196, 250, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *SQLite implementation of IPersistenceEngine. Thread-safe, supports single-writer/multiple-readers via WAL mode,  and handles automatic table setup, transaction management, and serialization.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] Its 11 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 62 verified out-edge(s) and 28 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x9** at systems/long_term_memory/store/sqlite_engine.py:63, 99, 132, 177, 181, 250 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/long_term_memory/store/sqlite_engine.py:125 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SILENT_EXCEPT_PASS x1** at systems/long_term_memory/store/sqlite_engine.py:181 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x9 @ 63,99,132,177,181,250,196,412,520); SQLITE_HANDLE(x1 @ 163); SWALLOWED_RETURN_DEFAULT(x1 @ 125); SILENT_EXCEPT_PASS(x1 @ 181).
- Dead callables in this file: `SQLitePersistence.db_path` L117, `SQLitePersistence.initialize_connection` L186, `SQLitePersistence.save_nodes` L253, `SQLitePersistence.fetch_nodes` L310, `SQLitePersistence.fetch_all_nodes` L393, `SQLitePersistence.delete_nodes` L474, `SQLitePersistence.begin_transaction` L489, `SQLitePersistence.commit_transaction` L497, `SQLitePersistence.rollback_transaction` L505, `SQLitePersistence.close` L513.
- 36 conditional wire(s) fire only under feature/config guards: ThreadConnectionWrapper.__init__, StorageError, StorageError, sqlite3.Connection.commit, StorageError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 12 dead callable(s) sit inside an otherwise live module.


---

## `systems/long_term_memory/system.py`

### Q1. WHAT IS IT?

- Path: `systems/long_term_memory/system.py:1-453` (verified length 453 lines, 20633 bytes).
- Classes: `LongTermMemorySystem` L38-453 (bases: ILongTermMemorySystem,ResourceClampMixin, 14 methods).
- Owned state: instance attributes `LongTermMemorySystem.config` L59, `LongTermMemorySystem.policy` L60, `LongTermMemorySystem.persistence` L63, `LongTermMemorySystem.embedding_provider` L64, `LongTermMemorySystem._lock` L67, `LongTermMemorySystem._write_lock` L68, `LongTermMemorySystem.state` L69, `LongTermMemorySystem._is_ready` L70, `LongTermMemorySystem._write_path_verified` L72, `LongTermMemorySystem._storage_faults` L73, `LongTermMemorySystem.episodic_store` L76, `LongTermMemorySystem.semantic_store` L77 (+14 more); SQLite handles ['from systems.long_term_memory.store.sqlite_engine import SQLitePersistence', 'vector_cache_file = db_path.replace(".db", "_vectors.pkl") if (db_path and db_path != ":memory:") else None']
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 95.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/system.py` x11 (e.g. `LongTermMemorySystem._transition_to`); `systems/brain_builder.py` x2 (e.g. `LongTermMemorySystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `LongTermMemorySystem.__init__`).

Outgoing callees/channels: `CALL LongTermMemorySystem._record_store_fault` x6; `CALL LongTermMemorySystem._transition_to` x4; `CALL IPersistenceEngine.fetch_all_nodes` x3; `CALL ConsolidationQueue.clear` x3; `CALL StoragePipeline.process_write` x3; `CALL RetrievalPipeline.__init__` x2; `CALL RetrievalPipeline` x2; `CALL RetrievalPipeline.shutdown` x2; `CALL ConsolidationQueue.start_commit` x2; `CALL ConsolidationQueue.mark_committed` x2; `CALL RetrievalRankingPolicy` x1; `CALL SQLitePersistence.__init__` x1.

Evidence lines: `systems/long_term_memory/system.py:60 -> systems/long_term_memory/pipeline/policy.py:RetrievalRankingPolicy`, `systems/long_term_memory/system.py:63 -> systems/long_term_memory/store/sqlite_engine.py:SQLitePersistence.__init__`, `systems/long_term_memory/system.py:63 -> systems/long_term_memory/store/sqlite_engine.py:SQLitePersistence`, `systems/long_term_memory/system.py:64 -> systems/long_term_memory/store/embedding.py:SmartEmbeddingProvider.__init__`, `systems/long_term_memory/system.py:64 -> systems/long_term_memory/store/embedding.py:SmartEmbeddingProvider`, `systems/long_term_memory/system.py:76 -> systems/long_term_memory/store/episodic.py:EpisodicStore.__init__`, `systems/long_term_memory/system.py:76 -> systems/long_term_memory/store/episodic.py:EpisodicStore`, `systems/long_term_memory/system.py:77 -> systems/long_term_memory/store/semantic.py:SemanticStore.__init__`.

```mermaid
flowchart LR
  nLongTermMemorySystem["LongTermMemorySystem (L38-453)"]
  nLongTermMemorySystem___init__ -->|"RetrievalRankingPolicy"| t_nRetrievalRankingPolicyRetrievalRankingPolicy["RetrievalRankingPolicy @systems/long_term_memory/pipeline/policy.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nSQLitePersistenceSQLitePersistence___init__["SQLitePersistence.__init__ @systems/long_term_memory/store/sqlite_engine.py"]
  nLongTermMemorySystem___init__ -->|"SQLitePersistence"| t_nSQLitePersistenceSQLitePersistence["SQLitePersistence @systems/long_term_memory/store/sqlite_engine.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nSmartEmbeddingProviderSmartEmbeddingProvider___init__["SmartEmbeddingProvider.__init__ @systems/long_term_memory/store/embedding.py"]
  nLongTermMemorySystem___init__ -->|"SmartEmbeddingProvider"| t_nSmartEmbeddingProviderSmartEmbeddingProvider["SmartEmbeddingProvider @systems/long_term_memory/store/embedding.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nEpisodicStoreEpisodicStore___init__["EpisodicStore.__init__ @systems/long_term_memory/store/episodic.py"]
  nLongTermMemorySystem___init__ -->|"EpisodicStore"| t_nEpisodicStoreEpisodicStore["EpisodicStore @systems/long_term_memory/store/episodic.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nSemanticStoreSemanticStore___init__["SemanticStore.__init__ @systems/long_term_memory/store/semantic.py"]
  nLongTermMemorySystem___init__ -->|"SemanticStore"| t_nSemanticStoreSemanticStore["SemanticStore @systems/long_term_memory/store/semantic.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nProceduralStoreProceduralStore___init__["ProceduralStore.__init__ @systems/long_term_memory/store/procedural.py"]
  nLongTermMemorySystem___init__ -->|"ProceduralStore"| t_nProceduralStoreProceduralStore["ProceduralStore @systems/long_term_memory/store/procedural.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nIdentityHistoryStoreIdentityHistoryStore___init__["IdentityHistoryStore.__init__ @systems/long_term_memory/store/identity_history.py"]
  nLongTermMemorySystem___init__ -->|"IdentityHistoryStore"| t_nIdentityHistoryStoreIdentityHistoryStore["IdentityHistoryStore @systems/long_term_memory/store/identity_history.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nVectorIndexVectorIndex___init__["VectorIndex.__init__ @systems/long_term_memory/index/vector_index.py"]
  nLongTermMemorySystem___init__ -->|"VectorIndex"| t_nVectorIndexVectorIndex["VectorIndex @systems/long_term_memory/index/vector_index.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nGraphIndexGraphIndex___init__["GraphIndex.__init__ @systems/long_term_memory/index/graph_index.py"]
  nLongTermMemorySystem___init__ -->|"GraphIndex"| t_nGraphIndexGraphIndex["GraphIndex @systems/long_term_memory/index/graph_index.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nTemporalIndexTemporalIndex___init__["TemporalIndex.__init__ @systems/long_term_memory/index/temporal_index.py"]
  nLongTermMemorySystem___init__ -->|"TemporalIndex"| t_nTemporalIndexTemporalIndex["TemporalIndex @systems/long_term_memory/index/temporal_index.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nKeywordIndexKeywordIndex___init__["KeywordIndex.__init__ @systems/long_term_memory/index/keyword_index.py"]
  nLongTermMemorySystem___init__ -->|"KeywordIndex"| t_nKeywordIndexKeywordIndex["KeywordIndex @systems/long_term_memory/index/keyword_index.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nIdentityIndexIdentityIndex___init__["IdentityIndex.__init__ @systems/long_term_memory/index/identity_index.py"]
  nLongTermMemorySystem___init__ -->|"IdentityIndex"| t_nIdentityIndexIdentityIndex["IdentityIndex @systems/long_term_memory/index/identity_index.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nGoalIndexGoalIndex___init__["GoalIndex.__init__ @systems/long_term_memory/index/goal_index.py"]
  nLongTermMemorySystem___init__ -->|"GoalIndex"| t_nGoalIndexGoalIndex["GoalIndex @systems/long_term_memory/index/goal_index.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nConsolidationQueueConsolidationQueue___init__["ConsolidationQueue.__init__ @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem___init__ -->|"ConsolidationQueue"| t_nConsolidationQueueConsolidationQueue["ConsolidationQueue @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nStage13_SleepQueueAccumulatorStage13_SleepQueueAccumulator__["Stage13_SleepQueueAccumulator.__init__ @systems/long_term_memory/pipeline/acquisition.py"]
  nLongTermMemorySystem___init__ -->|"Stage13_SleepQueueAccumulator"| t_nStage13_SleepQueueAccumulatorStage13_SleepQueueAccumulator["Stage13_SleepQueueAccumulator @systems/long_term_memory/pipeline/acquisition.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nKnowledgeAcquisitionPipelineKnowledgeAcquisitionPipeline___i["KnowledgeAcquisitionPipeline.__init__ @systems/long_term_memory/pipeline/acquisition.py"]
  nLongTermMemorySystem___init__ -->|"KnowledgeAcquisitionPipeline"| t_nKnowledgeAcquisitionPipelineKnowledgeAcquisitionPipeline["KnowledgeAcquisitionPipeline @systems/long_term_memory/pipeline/acquisition.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nAbstractionEngineAbstractionEngine___init__["AbstractionEngine.__init__ @systems/long_term_memory/abstraction.py"]
  nLongTermMemorySystem___init__ -->|"AbstractionEngine"| t_nAbstractionEngineAbstractionEngine["AbstractionEngine @systems/long_term_memory/abstraction.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nStoragePipelineStoragePipeline___init__["StoragePipeline.__init__ @systems/long_term_memory/pipeline/storage.py"]
  nLongTermMemorySystem___init__ -->|"StoragePipeline"| t_nStoragePipelineStoragePipeline["StoragePipeline @systems/long_term_memory/pipeline/storage.py"]
  nLongTermMemorySystem___init__ -->|"__init__"| t_nRetrievalPipelineRetrievalPipeline___init__["RetrievalPipeline.__init__ @systems/long_term_memory/pipeline/retrieval.py"]
  nLongTermMemorySystem___init__ -->|"RetrievalPipeline"| t_nRetrievalPipelineRetrievalPipeline["RetrievalPipeline @systems/long_term_memory/pipeline/retrieval.py"]
  nLongTermMemorySystem__transition_to -->|"InvalidLifecycleTransitionError"| t_nInvalidLifecycleTransitionErrorInvalidLifecycleTransitionErr["InvalidLifecycleTransitionError @interfaces/system_interfaces.py"]
  nLongTermMemorySystem_initialize -->|"_transition_to"| t_nLongTermMemorySystemLongTermMemorySystem__transition_to["LongTermMemorySystem._transition_to @systems/long_term_memory/system.py"]
  nLongTermMemorySystem_initialize -->|"initialize_connection"| t_nIPersistenceEngineIPersistenceEngine_initialize_connection["IPersistenceEngine.initialize_connection @systems/long_term_memory/store/base.py"]
  nLongTermMemorySystem_initialize -.->|"rollback_transaction"| t_nIPersistenceEngineIPersistenceEngine_rollback_transaction["IPersistenceEngine.rollback_transaction @systems/long_term_memory/store/base.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nVectorIndexVectorIndex_clear["VectorIndex.clear @systems/long_term_memory/index/vector_index.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nGraphIndexGraphIndex_clear["GraphIndex.clear @systems/long_term_memory/index/graph_index.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nTemporalIndexTemporalIndex_clear["TemporalIndex.clear @systems/world_model/graph/indexes/temporal_index.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nKeywordIndexKeywordIndex_clear["KeywordIndex.clear @systems/long_term_memory/index/keyword_index.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nIdentityIndexIdentityIndex_clear["IdentityIndex.clear @systems/long_term_memory/index/identity_index.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nGoalIndexGoalIndex_clear["GoalIndex.clear @systems/long_term_memory/index/goal_index.py"]
  nLongTermMemorySystem_initialize -->|"fetch_all_nodes"| t_nIPersistenceEngineIPersistenceEngine_fetch_all_nodes["IPersistenceEngine.fetch_all_nodes @systems/long_term_memory/store/base.py"]
  nLongTermMemorySystem_initialize -.->|"run_bootstrap"| t_nrun_bootstraprun_bootstrap["run_bootstrap @systems/long_term_memory/bootstrap.py"]
  nLongTermMemorySystem_initialize -.->|"_record_store_fault"| t_nLongTermMemorySystemLongTermMemorySystem__record_store_fault["LongTermMemorySystem._record_store_fault @systems/long_term_memory/system.py"]
  nLongTermMemorySystem_initialize -.->|"load_from_disk"| t_nVectorIndexVectorIndex_load_from_disk["VectorIndex.load_from_disk @systems/long_term_memory/index/vector_index.py"]
  nLongTermMemorySystem_initialize -->|"add"| t_nVectorIndexVectorIndex_add["VectorIndex.add @systems/long_term_memory/index/vector_index.py"]
  nLongTermMemorySystem_initialize -.->|"save_to_disk"| t_nVectorIndexVectorIndex_save_to_disk["VectorIndex.save_to_disk @systems/long_term_memory/index/vector_index.py"]
  nLongTermMemorySystem_initialize -->|"add"| t_nGraphIndexGraphIndex_add["GraphIndex.add @systems/long_term_memory/index/graph_index.py"]
  nLongTermMemorySystem_initialize -->|"add"| t_nTemporalIndexTemporalIndex_add["TemporalIndex.add @systems/long_term_memory/index/temporal_index.py"]
  nLongTermMemorySystem_initialize -->|"add"| t_nKeywordIndexKeywordIndex_add["KeywordIndex.add @systems/long_term_memory/index/keyword_index.py"]
  nLongTermMemorySystem_initialize -->|"add"| t_nIdentityIndexIdentityIndex_add["IdentityIndex.add @systems/long_term_memory/index/identity_index.py"]
  nLongTermMemorySystem_initialize -->|"add"| t_nGoalIndexGoalIndex_add["GoalIndex.add @systems/long_term_memory/index/goal_index.py"]
  nLongTermMemorySystem_initialize -->|"clear"| t_nConsolidationQueueConsolidationQueue_clear["ConsolidationQueue.clear @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem_initialize -.->|"shutdown"| t_nRetrievalPipelineRetrievalPipeline_shutdown["RetrievalPipeline.shutdown @systems/long_term_memory/pipeline/retrieval.py"]
  nLongTermMemorySystem_initialize -->|"__init__"| t_nRetrievalPipelineRetrievalPipeline___init__["RetrievalPipeline.__init__ @systems/long_term_memory/pipeline/retrieval.py"]
  nLongTermMemorySystem_initialize -->|"RetrievalPipeline"| t_nRetrievalPipelineRetrievalPipeline["RetrievalPipeline @systems/long_term_memory/pipeline/retrieval.py"]
  nLongTermMemorySystem_initialize -->|"_verify_write_path"| t_nLongTermMemorySystemLongTermMemorySystem__verify_write_path["LongTermMemorySystem._verify_write_path @systems/long_term_memory/system.py"]
  nLongTermMemorySystem_retrieve -->|"execute_retrieval"| t_nRetrievalPipelineRetrievalPipeline_execute_retrieval["RetrievalPipeline.execute_retrieval @systems/long_term_memory/pipeline/retrieval.py"]
  nLongTermMemorySystem_store -->|"enqueue"| t_nConsolidationQueueConsolidationQueue_enqueue["ConsolidationQueue.enqueue @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem_store -->|"start_commit"| t_nConsolidationQueueConsolidationQueue_start_commit["ConsolidationQueue.start_commit @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem_store -.->|"process_write"| t_nStoragePipelineStoragePipeline_process_write["StoragePipeline.process_write @systems/long_term_memory/pipeline/storage.py"]
  nLongTermMemorySystem_store -.->|"mark_committed"| t_nConsolidationQueueConsolidationQueue_mark_committed["ConsolidationQueue.mark_committed @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem_store -.->|"clear"| t_nConsolidationQueueConsolidationQueue_clear["ConsolidationQueue.clear @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem_store -.->|"_record_store_fault"| t_nLongTermMemorySystemLongTermMemorySystem__record_store_fault["LongTermMemorySystem._record_store_fault @systems/long_term_memory/system.py"]
  nLongTermMemorySystem_retract_belief_cascade -->|"retract_belief_cascade"| t_nAbstractionEngineAbstractionEngine_retract_belief_cascade["AbstractionEngine.retract_belief_cascade @systems/long_term_memory/abstraction.py"]
  nLongTermMemorySystem_induce_generalized_schema -->|"induce_generalized_schema"| t_nAbstractionEngineAbstractionEngine_induce_generalized_schema["AbstractionEngine.induce_generalized_schema @systems/long_term_memory/abstraction.py"]
  nLongTermMemorySystem_transfer_rule -->|"transfer_rule"| t_nAbstractionEngineAbstractionEngine_transfer_rule["AbstractionEngine.transfer_rule @systems/long_term_memory/abstraction.py"]
  nLongTermMemorySystem_shutdown -->|"_transition_to"| t_nLongTermMemorySystemLongTermMemorySystem__transition_to["LongTermMemorySystem._transition_to @systems/long_term_memory/system.py"]
  nLongTermMemorySystem_shutdown -->|"force_ready"| t_nConsolidationQueueConsolidationQueue_force_ready["ConsolidationQueue.force_ready @systems/long_term_memory/queue/consolidation_queue.py"]
  nLongTermMemorySystem_shutdown -->|"start_commit"| t_nConsolidationQueueConsolidationQueue_start_commit["ConsolidationQueue.start_commit @systems/long_term_memory/queue/consolidation_queue.py"]
  i_nSubsystemResolver_get_long_term_memory_systemsystems_brain_b["SubsystemResolver.get_long_term_memory_system"] --> nsystems_long_term_memory_system_py
  i_nSubsystemResolver_get_long_term_memory_systemsystems_brain_b["SubsystemResolver.get_long_term_memory_system"] --> nsystems_long_term_memory_system_py
  i_nSubsystemResolver_get_long_term_memory_systemsystems_languag["SubsystemResolver.get_long_term_memory_system"] --> nsystems_long_term_memory_system_py
  i_nSubsystemResolver_get_long_term_memory_systemsystems_languag["SubsystemResolver.get_long_term_memory_system"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_initializesystems_long_term_memory_syst["LongTermMemorySystem.initialize"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_storesystems_long_term_memory_system_py["LongTermMemorySystem.store"] --> nsystems_long_term_memory_system_py
  i_nLongTermMemorySystem_shutdownsystems_long_term_memory_system["LongTermMemorySystem.shutdown"] --> nsystems_long_term_memory_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LongTermMemorySystem.__init__` L60 -> `RetrievalRankingPolicy` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L63 -> `SQLitePersistence.__init__` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L63 -> `SQLitePersistence` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L64 -> `SmartEmbeddingProvider.__init__` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L64 -> `SmartEmbeddingProvider` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L76 -> `EpisodicStore.__init__` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L76 -> `EpisodicStore` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L77 -> `SemanticStore.__init__` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L77 -> `SemanticStore` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L78 -> `ProceduralStore.__init__` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L78 -> `ProceduralStore` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L79 -> `IdentityHistoryStore.__init__` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L79 -> `IdentityHistoryStore` [CALL/LIVE_WIRED]
1. `LongTermMemorySystem.__init__` L82 -> `VectorIndex.__init__` [CALL/LIVE_WIRED]

Error path: 17 handler(s) degrade silently (lines 171, 189, 201, 212, 286, 326, 391, 396, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Concrete implementation of ILongTermMemorySystem interface. Coordinates database persistence engines, specialized memory stores,  indexing pipelines, and consolidation queues.*.
- [INFERRED] The file is a systems module wired through 38 in-scope import(s).
- [INFERRED] Its 17 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 95 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x12** at systems/long_term_memory/system.py:171, 189, 201, 212, 286, 326 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at systems/long_term_memory/system.py:171, 411, 391, 396 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/long_term_memory/system.py:415 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x12 @ 171,189,201,212,286,326,415,411,391,396,434,438); SILENT_EXCEPT_PASS(x4 @ 171,411,391,396); SQLITE_HANDLE(x2 @ 12,197); SWALLOWED_RETURN_DEFAULT(x1 @ 415).
- Dead callables in this file: `LongTermMemorySystem.update_config` L46, `LongTermMemorySystem.name` L134, `LongTermMemorySystem.initialize` L153, `LongTermMemorySystem.retrieve` L257, `LongTermMemorySystem.store` L267, `LongTermMemorySystem.retract_belief_cascade` L294, `LongTermMemorySystem.induce_generalized_schema` L298, `LongTermMemorySystem.transfer_rule` L302, `LongTermMemorySystem.get_health_status` L420.
- 26 conditional wire(s) fire only under feature/config guards: IPersistenceEngine.rollback_transaction, run_bootstrap, IPersistenceEngine.fetch_all_nodes, LongTermMemorySystem._record_store_fault, VectorIndex.load_from_disk.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 9 dead callable(s) sit inside an otherwise live module.


---

## `systems/maintenance/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *systems/maintenance — Cognitive Maintenance & Offline Consolidation Engines.*

- Path: `systems/maintenance/__init__.py:1-23` (verified length 23 lines, 763 bytes).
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

- [INFERRED] Stated intent: *systems/maintenance — Cognitive Maintenance & Offline Consolidation Engines.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/maintenance/compression.py`

### Q1. WHAT IS IT?

- Path: `systems/maintenance/compression.py:1-85` (verified length 85 lines, 3786 bytes).
- Classes: `KnowledgeCompressionPipeline` L9-85 (bases: object, 3 methods).
- Owned state: instance attributes `KnowledgeCompressionPipeline.ltm_system` L20, `KnowledgeCompressionPipeline.policy_manager` L21, `KnowledgeCompressionPipeline._policy` L22
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `KnowledgeCompressionPipeline.__init__`).

Outgoing callees/channels: `CALL MaintenancePolicy` x1; `CALL ConceptNode` x1; `CALL TruthMetadata` x1.

Evidence lines: `systems/maintenance/compression.py:31 -> systems/maintenance/policy.py:MaintenancePolicy`, `systems/maintenance/compression.py:60 -> models/knowledge_rep.py:ConceptNode`, `systems/maintenance/compression.py:62 -> models/knowledge_rep.py:TruthMetadata`.

```mermaid
flowchart LR
  nKnowledgeCompressionPipeline["KnowledgeCompressionPipeline (L9-85)"]
  nKnowledgeCompressionPipeline_policy -->|"MaintenancePolicy"| t_nMaintenancePolicyMaintenancePolicy["MaintenancePolicy @systems/maintenance/policy.py"]
  nKnowledgeCompressionPipeline_compress_knowledge -.->|"ConceptNode"| t_nConceptNodeConceptNode["ConceptNode @models/knowledge_rep.py"]
  nKnowledgeCompressionPipeline_compress_knowledge -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  i_nExecutive___init__systems_executive_executive_py_400____syst["Executive.__init__"] --> nsystems_maintenance_compression_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_maintenance_compression_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `KnowledgeCompressionPipeline.policy` L31 -> `MaintenancePolicy` [CALL/LIVE_WIRED]
1. `KnowledgeCompressionPipeline.compress_knowledge` L60 -> `ConceptNode` [CALL/CONDITIONAL]
1. `KnowledgeCompressionPipeline.compress_knowledge` L62 -> `TruthMetadata` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 81)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Executes progressive multi-tier knowledge compression during DEEP_SLEEP: 1000 Raw Observations -> 100 Rules -> 20 Concepts -> 5 Principles -> 1 Universal Law.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/maintenance/compression.py:81 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 81).
- Dead callables in this file: `KnowledgeCompressionPipeline.policy` L25.
- 2 conditional wire(s) fire only under feature/config guards: ConceptNode, TruthMetadata.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/maintenance/curiosity.py`

### Q1. WHAT IS IT?

- Path: `systems/maintenance/curiosity.py:1-161` (verified length 161 lines, 7223 bytes).
- Classes: `CuriosityEngine` L9-160 (bases: object, 7 methods).
- Owned state: instance attributes `CuriosityEngine.world_model` L24, `CuriosityEngine.goal_system` L25, `CuriosityEngine.policy_manager` L26, `CuriosityEngine._policy` L27, `CuriosityEngine.high_risk_keywords` L28
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `CuriosityEngine.__init__`).

Outgoing callees/channels: `CALL GoalNode` x2; `CALL TruthMetadata` x2; `CALL MaintenancePolicy` x1; `CALL GoalPriority` x1; `CALL Goal` x1; `CALL GoalConstraint` x1.

Evidence lines: `systems/maintenance/curiosity.py:37 -> systems/maintenance/policy.py:MaintenancePolicy`, `systems/maintenance/curiosity.py:74 -> models/knowledge_rep.py:GoalNode`, `systems/maintenance/curiosity.py:76 -> models/knowledge_rep.py:TruthMetadata`, `systems/maintenance/curiosity.py:102 -> systems/goal/models.py:GoalPriority`, `systems/maintenance/curiosity.py:109 -> systems/goal/models.py:Goal`, `systems/maintenance/curiosity.py:114 -> systems/goal/models.py:GoalConstraint`, `systems/maintenance/curiosity.py:145 -> models/knowledge_rep.py:GoalNode`, `systems/maintenance/curiosity.py:147 -> models/knowledge_rep.py:TruthMetadata`.

```mermaid
flowchart LR
  nCuriosityEngine["CuriosityEngine (L9-160)"]
  nCuriosityEngine_policy -->|"MaintenancePolicy"| t_nMaintenancePolicyMaintenancePolicy["MaintenancePolicy @systems/maintenance/policy.py"]
  nCuriosityEngine_generate_curiosity_goals -.->|"GoalNode"| t_nGoalNodeGoalNode["GoalNode @models/knowledge_rep.py"]
  nCuriosityEngine_generate_curiosity_goals -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nCuriosityEngine_generate_curiosity_goals -.->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nCuriosityEngine_generate_curiosity_goals -.->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nCuriosityEngine_generate_curiosity_goals -.->|"GoalConstraint"| t_nGoalConstraintGoalConstraint["GoalConstraint @systems/goal/models.py"]
  nCuriosityEngine_evaluate_waking_curiosity -->|"GoalNode"| t_nGoalNodeGoalNode["GoalNode @models/knowledge_rep.py"]
  nCuriosityEngine_evaluate_waking_curiosity -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  i_nExecutive___init__systems_executive_executive_py_401____syst["Executive.__init__"] --> nsystems_maintenance_curiosity_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_maintenance_curiosity_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CuriosityEngine.policy` L37 -> `MaintenancePolicy` [CALL/LIVE_WIRED]
1. `CuriosityEngine.generate_curiosity_goals` L74 -> `GoalNode` [CALL/CONDITIONAL]
1. `CuriosityEngine.generate_curiosity_goals` L76 -> `TruthMetadata` [CALL/CONDITIONAL]
1. `CuriosityEngine.generate_curiosity_goals` L102 -> `GoalPriority` [CALL/CONDITIONAL]
1. `CuriosityEngine.generate_curiosity_goals` L109 -> `Goal` [CALL/CONDITIONAL]
1. `CuriosityEngine.generate_curiosity_goals` L114 -> `GoalConstraint` [CALL/CONDITIONAL]
1. `CuriosityEngine.evaluate_waking_curiosity` L145 -> `GoalNode` [CALL/LIVE_WIRED]
1. `CuriosityEngine.evaluate_waking_curiosity` L147 -> `TruthMetadata` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 92, 117)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Identifies low-confidence graph entities and knowledge gaps during sleep. Formulates research questions and seeds background GoalNodes into GoalRegistry for tomorrow.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/maintenance/curiosity.py:92, 117 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 92,117).
- Dead callables in this file: `CuriosityEngine.policy` L31, `CuriosityEngine.register_risk_keyword` L39, `CuriosityEngine.unregister_risk_keyword` L44, `CuriosityEngine.get_risk_keywords` L49, `CuriosityEngine.evaluate_waking_curiosity` L123.
- 5 conditional wire(s) fire only under feature/config guards: GoalNode, TruthMetadata, GoalPriority, Goal, GoalConstraint.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/maintenance/dream_engine.py`

### Q1. WHAT IS IT?

- Path: `systems/maintenance/dream_engine.py:1-114` (verified length 114 lines, 4967 bytes).
- Classes: `DreamEngine` L12-113 (bases: object, 6 methods).
- Owned state: instance attributes `DreamEngine._executive_ref` L23, `DreamEngine.policy_manager` L24, `DreamEngine._policy` L25
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `DreamEngine.__init__`); `systems/maintenance/dream_engine.py` x1 (e.g. `DreamEngine.run_dream_cycle`).

Outgoing callees/channels: `CALL MaintenancePolicy` x1; `CALL ObservationNode` x1; `CALL TruthMetadata` x1; `CALL DreamResult` x1; `CALL DreamEngine.run_dream_cycle` x1.

Evidence lines: `systems/maintenance/dream_engine.py:34 -> systems/maintenance/policy.py:MaintenancePolicy`, `systems/maintenance/dream_engine.py:71 -> models/knowledge_rep.py:ObservationNode`, `systems/maintenance/dream_engine.py:73 -> models/knowledge_rep.py:TruthMetadata`, `systems/maintenance/dream_engine.py:96 -> models/cycle_models.py:DreamResult`, `systems/maintenance/dream_engine.py:113 -> systems/maintenance/dream_engine.py:DreamEngine.run_dream_cycle`.

```mermaid
flowchart LR
  nDreamEngine["DreamEngine (L12-113)"]
  nDreamEngine_policy -->|"MaintenancePolicy"| t_nMaintenancePolicyMaintenancePolicy["MaintenancePolicy @systems/maintenance/policy.py"]
  nDreamEngine_run_dream_cycle -->|"ObservationNode"| t_nObservationNodeObservationNode["ObservationNode @models/knowledge_rep.py"]
  nDreamEngine_run_dream_cycle -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nDreamEngine_run_dream_cycle -->|"DreamResult"| t_nDreamResultDreamResult["DreamResult @models/cycle_models.py"]
  nDreamEngine_dream_drive -->|"run_dream_cycle"| t_nDreamEngineDreamEngine_run_dream_cycle["DreamEngine.run_dream_cycle @systems/maintenance/dream_engine.py"]
  i_nExecutive___init__systems_executive_executive_py_399____syst["Executive.__init__"] --> nsystems_maintenance_dream_engine_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_maintenance_dream_engine_py
  i_nDreamEngine_dream_drivesystems_maintenance_dream_engine_py_1["DreamEngine.dream_drive"] --> nsystems_maintenance_dream_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DreamEngine.policy` L34 -> `MaintenancePolicy` [CALL/LIVE_WIRED]
1. `DreamEngine.run_dream_cycle` L71 -> `ObservationNode` [CALL/LIVE_WIRED]
1. `DreamEngine.run_dream_cycle` L73 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `DreamEngine.run_dream_cycle` L96 -> `DreamResult` [CALL/LIVE_WIRED]
1. `DreamEngine.dream_drive` L113 -> `DreamEngine.run_dream_cycle` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Executes counterfactual simulation and synthetic scenario replay during DREAM_SLEEP. Operates in sandbox mode to ensure live state is never mutated directly.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DreamEngine.policy` L28, `DreamEngine.executive` L37, `DreamEngine.executive` L41, `DreamEngine.dream_drive` L108.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/maintenance/forgetting.py`

### Q1. WHAT IS IT?

- Path: `systems/maintenance/forgetting.py:1-95` (verified length 95 lines, 4293 bytes).
- Classes: `ForgettingEngine` L8-94 (bases: object, 3 methods).
- Owned state: instance attributes `ForgettingEngine.ltm_system` L19, `ForgettingEngine.world_model` L20, `ForgettingEngine.policy_manager` L21, `ForgettingEngine._policy` L22
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `ForgettingEngine.__init__`).

Outgoing callees/channels: `CALL MaintenancePolicy` x1.

Evidence lines: `systems/maintenance/forgetting.py:31 -> systems/maintenance/policy.py:MaintenancePolicy`.

```mermaid
flowchart LR
  nForgettingEngine["ForgettingEngine (L8-94)"]
  nForgettingEngine_policy -->|"MaintenancePolicy"| t_nMaintenancePolicyMaintenancePolicy["MaintenancePolicy @systems/maintenance/policy.py"]
  i_nExecutive___init__systems_executive_executive_py_397____syst["Executive.__init__"] --> nsystems_maintenance_forgetting_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_maintenance_forgetting_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ForgettingEngine.policy` L31 -> `MaintenancePolicy` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 78, 90)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Executes memory pruning, entity deduplication, transient decay, and contradiction tombstones during DEEP_SLEEP.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/maintenance/forgetting.py:78, 90 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 78,90).
- Dead callables in this file: `ForgettingEngine.policy` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/maintenance/morning_planner.py`

### Q1. WHAT IS IT?

- Path: `systems/maintenance/morning_planner.py:1-55` (verified length 55 lines, 2183 bytes).
- Classes: `MorningPlanner` L9-55 (bases: object, 2 methods).
- Owned state: instance attributes `MorningPlanner.goal_system` L14
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `MorningPlanner.__init__`).

Outgoing callees/channels: `CALL PlanNode` x1; `CALL TruthMetadata` x1.

Evidence lines: `systems/maintenance/morning_planner.py:36 -> models/knowledge_rep.py:PlanNode`, `systems/maintenance/morning_planner.py:38 -> models/knowledge_rep.py:TruthMetadata`.

```mermaid
flowchart LR
  nMorningPlanner["MorningPlanner (L9-55)"]
  nMorningPlanner_synthesize_morning_agenda -->|"PlanNode"| t_nPlanNodePlanNode["PlanNode @models/knowledge_rep.py"]
  nMorningPlanner_synthesize_morning_agenda -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  i_nExecutive___init__systems_executive_executive_py_402____syst["Executive.__init__"] --> nsystems_maintenance_morning_planner_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_maintenance_morning_planner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MorningPlanner.synthesize_morning_agenda` L36 -> `PlanNode` [CALL/LIVE_WIRED]
1. `MorningPlanner.synthesize_morning_agenda` L38 -> `TruthMetadata` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 33)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Synthesizes active goals and constructs a daily PlanNode agenda before waking up.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/maintenance/morning_planner.py:33 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 33).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/maintenance/policy.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — MAINTENANCE SUBSYSTEM POLICY & ADAPTATION ENGINE =============================================================*

- Path: `systems/maintenance/policy.py:1-142` (verified length 142 lines, 8227 bytes).
- Classes: `MaintenancePolicy` L21-116 (bases: object, 3 methods); `MaintenancePolicyManager` L119-142 (bases: object, 4 methods).
- Owned state: instance attributes `MaintenancePolicyManager._policy` L125, `MaintenancePolicyManager._lock` L126
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x1 (e.g. `MaintenancePolicyManager.__init__`); `systems/maintenance/compression.py` x1 (e.g. `MaintenancePolicy`); `systems/maintenance/curiosity.py` x1 (e.g. `MaintenancePolicy`); `systems/maintenance/dream_engine.py` x1 (e.g. `MaintenancePolicy`); `systems/maintenance/forgetting.py` x1 (e.g. `MaintenancePolicy`).

```mermaid
flowchart LR
  nMaintenancePolicy["MaintenancePolicy (L21-116)"]
  nMaintenancePolicyManager["MaintenancePolicyManager (L119-142)"]
  i_nExecutive___init__systems_executive_executive_py_396____syst["Executive.__init__"] --> nsystems_maintenance_policy_py
  i_nKnowledgeCompressionPipeline_policysystems_maintenance_compr["KnowledgeCompressionPipeline.policy"] --> nsystems_maintenance_policy_py
  i_nCuriosityEngine_policysystems_maintenance_curiosity_py_37___["CuriosityEngine.policy"] --> nsystems_maintenance_policy_py
  i_nDreamEngine_policysystems_maintenance_dream_engine_py_34____["DreamEngine.policy"] --> nsystems_maintenance_policy_py
  i_nForgettingEngine_policysystems_maintenance_forgetting_py_31_["ForgettingEngine.policy"] --> nsystems_maintenance_policy_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — MAINTENANCE SUBSYSTEM POLICY & ADAPTATION ENGINE =============================================================*.
- [INFERRED] Class-level contract: *Subsystem-level configuration policy for cognitive maintenance operations including memory pruning, knowledge compression, counterfactual dreaming, and curiosity exploration. Strictly validated with b*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `MaintenancePolicy.evolve` L74, `MaintenancePolicyManager.policy` L129, `MaintenancePolicyManager.adapt_policy` L133, `MaintenancePolicyManager.get_policy_dict` L140.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/maintenance/reflection.py`

### Q1. WHAT IS IT?

- Path: `systems/maintenance/reflection.py:1-77` (verified length 77 lines, 3240 bytes).
- Classes: `ReflectionEngine` L10-77 (bases: object, 2 methods).
- Owned state: instance attributes `ReflectionEngine.ltm_system` L16
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `ReflectionEngine.__init__`).

Outgoing callees/channels: `CALL RuleNode` x1; `CALL TruthMetadata` x1; `CALL LearningResult` x1; `CALL ReflectionResult` x1.

Evidence lines: `systems/maintenance/reflection.py:40 -> models/knowledge_rep.py:RuleNode`, `systems/maintenance/reflection.py:42 -> models/knowledge_rep.py:TruthMetadata`, `systems/maintenance/reflection.py:62 -> models/cycle_models.py:LearningResult`, `systems/maintenance/reflection.py:72 -> models/cycle_models.py:ReflectionResult`.

```mermaid
flowchart LR
  nReflectionEngine["ReflectionEngine (L10-77)"]
  nReflectionEngine_reflect_on_day -->|"RuleNode"| t_nRuleNodeRuleNode["RuleNode @models/knowledge_rep.py"]
  nReflectionEngine_reflect_on_day -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nReflectionEngine_reflect_on_day -.->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @models/cycle_models.py"]
  nReflectionEngine_reflect_on_day -->|"ReflectionResult"| t_nReflectionResultReflectionResult["ReflectionResult @models/cycle_models.py"]
  i_nExecutive___init__systems_executive_executive_py_398____syst["Executive.__init__"] --> nsystems_maintenance_reflection_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_maintenance_reflection_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ReflectionEngine.reflect_on_day` L40 -> `RuleNode` [CALL/LIVE_WIRED]
1. `ReflectionEngine.reflect_on_day` L42 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `ReflectionEngine.reflect_on_day` L62 -> `LearningResult` [CALL/CONDITIONAL]
1. `ReflectionEngine.reflect_on_day` L72 -> `ReflectionResult` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 69)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Independent meta-cognitive reflection engine. Reviews prediction failures, determines root causes, and synthesizes RuleNodes into LTM.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: append-only event log with derived indices, versus multiple ad-hoc SQLite tables.
- Canon anchor: Laws 7, 10, 15, 19 (episodic provenance, consolidation) (`03 §2 episodic memory; 03 §4.4 consolidation`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at systems/maintenance/reflection.py:31 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x1** at systems/maintenance/reflection.py:69 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 31); BROAD_EXCEPT(x1 @ 69).
- 1 conditional wire(s) fire only under feature/config guards: LearningResult.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

