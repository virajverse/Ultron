# ULTRON Codebase Audit — Full Inventory Manifest

Scope is taken only from `CODEBASE_AUDIT_SYSTEM_PROMPT.md`: root entrypoints, `models/`, `interfaces/`, `systems/` (brain_builder + 20 subpackages), `Runtime/`, `Connector/`, core config `.yaml/.json`, plus `observatory/` (named in the Phase-2 strata).

**Status values:** `VERIFIED_DONE` = file fully parsed and reported with Q1–Q7 + a graph in `modules/<slice>.md`. The audit does not use `PENDING` or `IN_PROGRESS` for any in-scope file; nothing was skipped.

**Read method:** `AST_FULL_SCAN` = every line parsed by the extractor (`tools/03_extract.py`); `MANUAL+AST` = additionally read as text at the cited ranges for this report.


## Slice `s00_root_entrypoints` — Root entrypoints (11 files, 3583 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `boot_manager.py` | 840 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 56 | MANUAL+AST |
| `brain.py` | 511 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 71 | MANUAL+AST |
| `cli_chat.py` | 84 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 2 | AST_FULL_SCAN |
| `debug_goal.py` | 45 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 3 | AST_FULL_SCAN |
| `mind.py` | 59 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 2 | MANUAL+AST |
| `restore_db.py` | 32 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 1 | AST_FULL_SCAN |
| `run_recon.py` | 98 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 2 | AST_FULL_SCAN |
| `run_ultron.py` | 708 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 34 | MANUAL+AST |
| `self.py` | 224 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 23 | MANUAL+AST |
| `ultron_cli.py` | 646 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 80 | AST_FULL_SCAN |
| `wake_brain_v3.py` | 336 | s00_root_entrypoints | VERIFIED_DONE | `modules/s00_root_entrypoints.md` | 20 | AST_FULL_SCAN |

## Slice `s00_root_entrypoints_calldag` — Root test scripts (context only) (5 files, 325 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `test_executive_holistic_routing.py` | 49 | s00_root_entrypoints_calldag | VERIFIED_DONE | `modules/s00_root_entrypoints_calldag.md` | 3 | AST_FULL_SCAN |
| `test_executive_implicit_routing.py` | 81 | s00_root_entrypoints_calldag | VERIFIED_DONE | `modules/s00_root_entrypoints_calldag.md` | 3 | AST_FULL_SCAN |
| `test_language_strength.py` | 75 | s00_root_entrypoints_calldag | VERIFIED_DONE | `modules/s00_root_entrypoints_calldag.md` | 2 | AST_FULL_SCAN |
| `test_wake_and_route.py` | 55 | s00_root_entrypoints_calldag | VERIFIED_DONE | `modules/s00_root_entrypoints_calldag.md` | 5 | AST_FULL_SCAN |
| `test_zero_hint.py` | 65 | s00_root_entrypoints_calldag | VERIFIED_DONE | `modules/s00_root_entrypoints_calldag.md` | 2 | AST_FULL_SCAN |

## Slice `s01_models` — models/ (9 files, 2337 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `models/__init__.py` | 55 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 0 | AST_FULL_SCAN |
| `models/cognitive_state.py` | 43 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 0 | AST_FULL_SCAN |
| `models/continuity_models.py` | 71 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 0 | AST_FULL_SCAN |
| `models/cycle_models.py` | 1073 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 0 | AST_FULL_SCAN |
| `models/ear_models.py` | 221 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 3 | AST_FULL_SCAN |
| `models/knowledge_rep.py` | 361 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 1 | AST_FULL_SCAN |
| `models/manipulator_models.py` | 145 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 0 | AST_FULL_SCAN |
| `models/model_registry.py` | 166 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 4 | AST_FULL_SCAN |
| `models/telemetry_models.py` | 202 | s01_models | VERIFIED_DONE | `modules/s01_models.md` | 0 | AST_FULL_SCAN |

## Slice `s02_interfaces` — interfaces/ (4 files, 783 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `interfaces/__init__.py` | 1 | s02_interfaces | VERIFIED_DONE | `modules/s02_interfaces.md` | 0 | AST_FULL_SCAN |
| `interfaces/brain_interfaces.py` | 80 | s02_interfaces | VERIFIED_DONE | `modules/s02_interfaces.md` | 0 | AST_FULL_SCAN |
| `interfaces/manipulator_interfaces.py` | 87 | s02_interfaces | VERIFIED_DONE | `modules/s02_interfaces.md` | 0 | AST_FULL_SCAN |
| `interfaces/system_interfaces.py` | 615 | s02_interfaces | VERIFIED_DONE | `modules/s02_interfaces.md` | 3 | AST_FULL_SCAN |

## Slice `s03_brain_builder` — systems/brain_builder.py (2 files, 378 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/__init__.py` | 26 | s03_brain_builder | VERIFIED_DONE | `modules/s03_brain_builder.md` | 0 | AST_FULL_SCAN |
| `systems/brain_builder.py` | 352 | s03_brain_builder | VERIFIED_DONE | `modules/s03_brain_builder.md` | 103 | MANUAL+AST |

## Slice `s04_systems_attention_causal_common` — attention + causal_reasoning + common (19 files, 2985 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/attention/__init__.py` | 7 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/engines/biasing.py` | 72 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/engines/novelty.py` | 28 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/engines/priority.py` | 36 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/engines/saliency.py` | 14 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/exceptions.py` | 24 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/pipeline/budget.py` | 56 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/pipeline/decay.py` | 10 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/pipeline/interrupt.py` | 43 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 2 | AST_FULL_SCAN |
| `systems/attention/pipeline/metrics.py` | 100 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 1 | AST_FULL_SCAN |
| `systems/attention/pipeline/scheduler.py` | 25 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/attention/pipeline/strategy.py` | 36 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 1 | AST_FULL_SCAN |
| `systems/attention/system.py` | 723 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 80 | AST_FULL_SCAN |
| `systems/causal_reasoning/__init__.py` | 35 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/causal_reasoning/engine.py` | 1034 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 63 | AST_FULL_SCAN |
| `systems/causal_reasoning/graph.py` | 459 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 38 | AST_FULL_SCAN |
| `systems/causal_reasoning/models.py` | 219 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 9 | AST_FULL_SCAN |
| `systems/common/__init__.py` | 7 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |
| `systems/common/resource_estimators.py` | 57 | s04_systems_attention_causal_common | VERIFIED_DONE | `modules/s04_systems_attention_causal_common.md` | 0 | AST_FULL_SCAN |

## Slice `s05_systems_decision_emotion` — decision + emotion (48 files, 4043 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/decision/__init__.py` | 14 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/abstractions/__init__.py` | 13 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/abstractions/budget_manager.py` | 9 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/abstractions/history_backend.py` | 14 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/abstractions/hook_registry.py` | 10 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/abstractions/statistics.py` | 9 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/analysis/candidate_generator.py` | 123 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 5 | AST_FULL_SCAN |
| `systems/decision/analysis/confidence_calculator.py` | 62 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 2 | AST_FULL_SCAN |
| `systems/decision/analysis/explanation_generator.py` | 86 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 4 | AST_FULL_SCAN |
| `systems/decision/analysis/opportunity_analyzer.py` | 26 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/analysis/risk_analyzer.py` | 50 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/analysis/tradeoff_analyzer.py` | 23 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/budget/manager.py` | 82 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 2 | AST_FULL_SCAN |
| `systems/decision/config.py` | 24 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/config_loader.py` | 106 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 6 | AST_FULL_SCAN |
| `systems/decision/evidence/__init__.py` | 4 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/evidence/learned_evidence_resolver.py` | 319 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 12 | AST_FULL_SCAN |
| `systems/decision/exceptions.py` | 41 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/factory.py` | 90 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 6 | AST_FULL_SCAN |
| `systems/decision/health/monitor.py` | 65 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 9 | AST_FULL_SCAN |
| `systems/decision/history/backend.py` | 276 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 34 | AST_FULL_SCAN |
| `systems/decision/hooks/registry.py` | 70 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 5 | AST_FULL_SCAN |
| `systems/decision/interfaces.py` | 115 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/mapper.py` | 29 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 1 | AST_FULL_SCAN |
| `systems/decision/metrics/metrics.py` | 40 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 2 | AST_FULL_SCAN |
| `systems/decision/metrics/telemetry.py` | 31 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 2 | AST_FULL_SCAN |
| `systems/decision/models.py` | 279 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 13 | AST_FULL_SCAN |
| `systems/decision/ranking/ranker.py` | 104 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 5 | AST_FULL_SCAN |
| `systems/decision/ranking/scorer.py` | 100 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 18 | AST_FULL_SCAN |
| `systems/decision/ranking/tie_breaker.py` | 22 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/registry.py` | 51 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 8 | AST_FULL_SCAN |
| `systems/decision/replay.py` | 78 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 7 | AST_FULL_SCAN |
| `systems/decision/serialization/deserializer.py` | 87 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 8 | AST_FULL_SCAN |
| `systems/decision/serialization/migration.py` | 34 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 1 | AST_FULL_SCAN |
| `systems/decision/serialization/serializer.py` | 64 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 3 | AST_FULL_SCAN |
| `systems/decision/statistics/tracker.py` | 80 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 5 | AST_FULL_SCAN |
| `systems/decision/system.py` | 397 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 37 | AST_FULL_SCAN |
| `systems/decision/validation/constraint_validator.py` | 43 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/validation/policy_validator.py` | 41 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/decision/validation/validators.py` | 62 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 11 | AST_FULL_SCAN |
| `systems/emotion/__init__.py` | 18 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/emotion/config.py` | 80 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 8 | AST_FULL_SCAN |
| `systems/emotion/core/empathy_mirror.py` | 193 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 10 | AST_FULL_SCAN |
| `systems/emotion/core/plutchik_wheel.py` | 108 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 2 | AST_FULL_SCAN |
| `systems/emotion/core/vocal_affect_mapper.py` | 49 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/emotion/interfaces.py` | 37 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 0 | AST_FULL_SCAN |
| `systems/emotion/models.py` | 118 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 3 | AST_FULL_SCAN |
| `systems/emotion/system.py` | 267 | s05_systems_decision_emotion | VERIFIED_DONE | `modules/s05_systems_decision_emotion.md` | 32 | AST_FULL_SCAN |

## Slice `s06_systems_executive` — executive (38 files, 11041 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/executive/__init__.py` | 1 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/arbitrator.py` | 132 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 3 | AST_FULL_SCAN |
| `systems/executive/capability.py` | 44 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 3 | AST_FULL_SCAN |
| `systems/executive/clock.py` | 115 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 10 | AST_FULL_SCAN |
| `systems/executive/cognitive_orchestrator.py` | 457 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 49 | AST_FULL_SCAN |
| `systems/executive/compatibility.py` | 61 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 3 | AST_FULL_SCAN |
| `systems/executive/config.py` | 86 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 2 | AST_FULL_SCAN |
| `systems/executive/connector_device_adapter.py` | 358 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 29 | AST_FULL_SCAN |
| `systems/executive/data/persistent_session.json` | 1 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 1 | AST_FULL_SCAN |
| `systems/executive/data/runtime_session.json` | 11 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 1 | AST_FULL_SCAN |
| `systems/executive/decision_engine.py` | 29 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 2 | AST_FULL_SCAN |
| `systems/executive/device_adapters.py` | 140 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 16 | AST_FULL_SCAN |
| `systems/executive/diagnostics.py` | 157 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 12 | AST_FULL_SCAN |
| `systems/executive/discovery.py` | 136 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 7 | AST_FULL_SCAN |
| `systems/executive/environment_simulator.py` | 114 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/event_bus.py` | 153 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 11 | AST_FULL_SCAN |
| `systems/executive/executive.py` | 6588 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 548 | MANUAL+AST |
| `systems/executive/feature_flags.py` | 28 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 1 | AST_FULL_SCAN |
| `systems/executive/hooks.py` | 64 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 3 | AST_FULL_SCAN |
| `systems/executive/lifecycle_manager.py` | 53 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 4 | MANUAL+AST |
| `systems/executive/lock_manager.py` | 116 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 7 | AST_FULL_SCAN |
| `systems/executive/manifest.py` | 54 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 7 | AST_FULL_SCAN |
| `systems/executive/profiler.py` | 174 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 1 | AST_FULL_SCAN |
| `systems/executive/resolver.py` | 45 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource/__init__.py` | 25 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource/evidence.py` | 54 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource/health.py` | 81 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource/leak_detection.py` | 118 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 4 | AST_FULL_SCAN |
| `systems/executive/resource/leak_source.py` | 65 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource/recovery.py` | 201 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 3 | AST_FULL_SCAN |
| `systems/executive/resource/self_monitor.py` | 40 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource/telemetry.py` | 121 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 0 | AST_FULL_SCAN |
| `systems/executive/resource_clamp_mixin.py` | 29 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 3 | AST_FULL_SCAN |
| `systems/executive/resource_manager.py` | 243 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 26 | AST_FULL_SCAN |
| `systems/executive/scheduler.py` | 176 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 11 | AST_FULL_SCAN |
| `systems/executive/snapshot.py` | 147 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 8 | AST_FULL_SCAN |
| `systems/executive/supervisor.py` | 549 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 25 | AST_FULL_SCAN |
| `systems/executive/validator.py` | 75 | s06_systems_executive | VERIFIED_DONE | `modules/s06_systems_executive.md` | 2 | AST_FULL_SCAN |

## Slice `s07_systems_goal_identity` — goal + identity (76 files, 5838 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/goal/__init__.py` | 50 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/arbiter.py` | 30 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/budget.py` | 35 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/goal/config.py` | 12 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/exceptions.py` | 19 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/factory.py` | 92 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 6 | AST_FULL_SCAN |
| `systems/goal/hierarchy.py` | 57 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 10 | AST_FULL_SCAN |
| `systems/goal/history.py` | 45 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/goal/hooks.py` | 37 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/goal/interfaces.py` | 69 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/manager/__init__.py` | 11 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/manager/activation_manager.py` | 27 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/goal/manager/completion_manager.py` | 66 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 8 | AST_FULL_SCAN |
| `systems/goal/manager/lifecycle_manager.py` | 54 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 7 | AST_FULL_SCAN |
| `systems/goal/manager/transition_manager.py` | 60 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/goal/models.py` | 240 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/goal/persistence/__init__.py` | 6 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/persistence/goal_store.py` | 453 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 42 | AST_FULL_SCAN |
| `systems/goal/planner/__init__.py` | 11 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/planner/cbr_engine.py` | 233 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 23 | AST_FULL_SCAN |
| `systems/goal/planner/constraint_builder.py` | 29 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/goal/planner/decomposition.py` | 180 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 8 | AST_FULL_SCAN |
| `systems/goal/planner/htn_planner.py` | 282 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 15 | AST_FULL_SCAN |
| `systems/goal/planner/planner.py` | 25 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 6 | AST_FULL_SCAN |
| `systems/goal/planner/primitive_registry.py` | 214 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/goal/planner/template_expander.py` | 72 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 5 | AST_FULL_SCAN |
| `systems/goal/prioritizer/__init__.py` | 11 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/prioritizer/fusion.py` | 21 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/prioritizer/prioritizer.py` | 34 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 4 | AST_FULL_SCAN |
| `systems/goal/prioritizer/scorer.py` | 44 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/registry/__init__.py` | 11 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/registry/indexes.py` | 51 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/registry/persistence.py` | 133 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 8 | AST_FULL_SCAN |
| `systems/goal/registry/registry.py` | 152 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 16 | AST_FULL_SCAN |
| `systems/goal/registry/snapshots.py` | 47 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/goal/stack.py` | 116 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 11 | AST_FULL_SCAN |
| `systems/goal/statistics.py` | 76 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 10 | AST_FULL_SCAN |
| `systems/goal/system.py` | 486 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 87 | AST_FULL_SCAN |
| `systems/goal/tracker/__init__.py` | 11 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/tracker/distance.py` | 18 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/goal/tracker/milestones.py` | 38 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/tracker/progress.py` | 10 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/goal/tracker/tracker.py` | 29 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 4 | AST_FULL_SCAN |
| `systems/identity/__init__.py` | 3 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/beliefs/resolver.py` | 13 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/budget/manager.py` | 32 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/config.py` | 44 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/identity/config_loader.py` | 37 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/identity/consistency/engine.py` | 50 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/constants/metadata.py` | 16 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/core/creator_authenticator.py` | 114 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/identity/core/identity_core.py` | 17 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/evolution/manager.py` | 28 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/exceptions.py` | 19 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/health/monitor.py` | 39 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/history/backend.py` | 30 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/identity/hooks/registry.py` | 33 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/interfaces.py` | 48 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/models.py` | 126 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/preferences/manager.py` | 21 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/registry.py` | 32 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 3 | AST_FULL_SCAN |
| `systems/identity/relationships/manager.py` | 20 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 4 | AST_FULL_SCAN |
| `systems/identity/replay/manager.py` | 68 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 6 | AST_FULL_SCAN |
| `systems/identity/roles/manager.py` | 17 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/self_store.py` | 475 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 56 | AST_FULL_SCAN |
| `systems/identity/serialization/__init__.py` | 4 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/serialization/deserializer.py` | 69 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 8 | AST_FULL_SCAN |
| `systems/identity/serialization/serializer.py` | 58 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 0 | AST_FULL_SCAN |
| `systems/identity/statistics/tracker.py` | 63 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 4 | AST_FULL_SCAN |
| `systems/identity/storage/identity_profile.json` | 81 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/system.py` | 487 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 91 | AST_FULL_SCAN |
| `systems/identity/traits/manager.py` | 28 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/trust/manager.py` | 13 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/validation/belief_validator.py` | 20 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 2 | AST_FULL_SCAN |
| `systems/identity/validation/continuity_validator.py` | 21 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |
| `systems/identity/validation/drift_validator.py` | 15 | s07_systems_goal_identity | VERIFIED_DONE | `modules/s07_systems_goal_identity.md` | 1 | AST_FULL_SCAN |

## Slice `s08_systems_language_learning` — language + learning (109 files, 20008 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/language/__init__.py` | 5 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/backup/brain_builder_pre_root_cause_fix.py` | 317 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 101 | AST_FULL_SCAN |
| `systems/language/backup/factory_pre_task001_1792522000.py` | 198 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 94 | AST_FULL_SCAN |
| `systems/language/backup/system_pre_root_cause_fix.py` | 1043 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 68 | AST_FULL_SCAN |
| `systems/language/backup/system_pre_task001_1792522000.py` | 1072 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 68 | AST_FULL_SCAN |
| `systems/language/budget/manager.py` | 32 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/language/config.py` | 31 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/config_loader.py` | 44 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/constants/metadata.py` | 22 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/conversation/manager.py` | 35 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 9 | AST_FULL_SCAN |
| `systems/language/conversation/session.py` | 53 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/exceptions.py` | 23 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/factory.py` | 159 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 93 | AST_FULL_SCAN |
| `systems/language/foundation/__init__.py` | 145 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/foundation/acquisition_models.py` | 298 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/foundation/communication_policy_engine.py` | 276 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 8 | AST_FULL_SCAN |
| `systems/language/foundation/dialogue_continuity_engine.py` | 347 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 26 | AST_FULL_SCAN |
| `systems/language/foundation/dialogue_models.py` | 190 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/foundation/grammar_engine.py` | 447 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 20 | AST_FULL_SCAN |
| `systems/language/foundation/grammar_models.py` | 388 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/foundation/knowledge_acquisition_engine.py` | 515 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 38 | AST_FULL_SCAN |
| `systems/language/foundation/language_realizer.py` | 416 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 26 | AST_FULL_SCAN |
| `systems/language/foundation/lexical_models.py` | 229 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/foundation/lexical_store.py` | 577 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 42 | AST_FULL_SCAN |
| `systems/language/foundation/meaning_models.py` | 159 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/foundation/morphology_engine.py` | 341 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 17 | AST_FULL_SCAN |
| `systems/language/foundation/policy_models.py` | 185 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/foundation/realization_models.py` | 155 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/grounding/__init__.py` | 8 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/grounding/grounding_bridge.py` | 666 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 26 | AST_FULL_SCAN |
| `systems/language/health/monitor.py` | 46 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/history/backend.py` | 142 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 15 | AST_FULL_SCAN |
| `systems/language/hooks/registry.py` | 35 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/language/interfaces.py` | 125 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/models.py` | 492 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 9 | AST_FULL_SCAN |
| `systems/language/pipeline/clarification.py` | 92 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 9 | AST_FULL_SCAN |
| `systems/language/pipeline/fast_semantic_model.py` | 185 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 14 | AST_FULL_SCAN |
| `systems/language/pipeline/formatter.py` | 37 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/language/pipeline/grounding.py` | 83 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 7 | AST_FULL_SCAN |
| `systems/language/pipeline/ingestion.py` | 16 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/pipeline/intent_engine.py` | 703 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 78 | MANUAL+AST |
| `systems/language/pipeline/parser.py` | 155 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 27 | AST_FULL_SCAN |
| `systems/language/pipeline/planner.py` | 53 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/language/pipeline/reference_resolver.py` | 330 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 26 | AST_FULL_SCAN |
| `systems/language/pipeline/response_validator.py` | 36 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/pipeline/safety.py` | 11 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/pipeline/semantic_interpreter.py` | 316 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 47 | AST_FULL_SCAN |
| `systems/language/prompts/compositor.py` | 72 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 4 | AST_FULL_SCAN |
| `systems/language/prompts/manager.py` | 40 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 5 | AST_FULL_SCAN |
| `systems/language/providers/reasoning.py` | 267 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 10 | AST_FULL_SCAN |
| `systems/language/providers/translation.py` | 100 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 9 | AST_FULL_SCAN |
| `systems/language/registry.py` | 212 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 26 | AST_FULL_SCAN |
| `systems/language/replay/manager.py` | 15 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/serialization/__init__.py` | 3 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/language/serialization/deserializer.py` | 669 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 95 | AST_FULL_SCAN |
| `systems/language/serialization/migration.py` | 10 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/serialization/serializer.py` | 523 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 33 | AST_FULL_SCAN |
| `systems/language/statistics/tracker.py` | 29 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/system.py` | 1612 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 124 | AST_FULL_SCAN |
| `systems/language/validation/acquisition_validator.py` | 153 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 6 | AST_FULL_SCAN |
| `systems/language/validation/dialogue_validator.py` | 91 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 4 | AST_FULL_SCAN |
| `systems/language/validation/grammar_validator.py` | 160 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 8 | AST_FULL_SCAN |
| `systems/language/validation/lexical_validator.py` | 173 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 4 | AST_FULL_SCAN |
| `systems/language/validation/meaning_validator.py` | 149 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/validation/policy_validator.py` | 97 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/validation/prompt_validator.py` | 13 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/validation/provider_validator.py` | 10 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/language/validation/realization_validator.py` | 95 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/language/validation/schema_validator.py` | 11 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/language/validation/session_validator.py` | 15 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/__init__.py` | 15 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/learning/adapter.py` | 66 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 4 | AST_FULL_SCAN |
| `systems/learning/analysis/experience.py` | 45 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 3 | AST_FULL_SCAN |
| `systems/learning/analysis/outcome_comparator.py` | 24 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/analysis/prediction_error.py` | 21 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/analysis/reward_analyzer.py` | 22 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/budget/budget_manager.py` | 61 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 7 | AST_FULL_SCAN |
| `systems/learning/budget/estimator.py` | 39 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/config.py` | 41 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/config_builder.py` | 57 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/config_loader.py` | 45 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 4 | AST_FULL_SCAN |
| `systems/learning/context.py` | 8 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/learning/dream_consolidation.py` | 341 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 17 | AST_FULL_SCAN |
| `systems/learning/exceptions.py` | 15 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/learning/executors.py` | 214 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 8 | AST_FULL_SCAN |
| `systems/learning/factory.py` | 118 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 54 | AST_FULL_SCAN |
| `systems/learning/health/health_monitor.py` | 63 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/history/backends.py` | 270 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 45 | AST_FULL_SCAN |
| `systems/learning/history/history.py` | 39 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 6 | AST_FULL_SCAN |
| `systems/learning/hooks/hooks_registry.py` | 70 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 5 | AST_FULL_SCAN |
| `systems/learning/interfaces.py` | 106 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/learning/learning_engines/concept_synthesis.py` | 150 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 5 | AST_FULL_SCAN |
| `systems/learning/learning_engines/knowledge_learning.py` | 212 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 12 | AST_FULL_SCAN |
| `systems/learning/learning_engines/pattern_extractor.py` | 26 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/learning_engines/policy_learning.py` | 202 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 11 | AST_FULL_SCAN |
| `systems/learning/learning_engines/skill_learning.py` | 243 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 16 | AST_FULL_SCAN |
| `systems/learning/metrics/metrics.py` | 25 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/metrics/telemetry.py` | 24 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/models.py` | 166 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 14 | AST_FULL_SCAN |
| `systems/learning/persistence/__init__.py` | 2 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 0 | AST_FULL_SCAN |
| `systems/learning/persistence/learning_store.py` | 297 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 35 | AST_FULL_SCAN |
| `systems/learning/proposals/proposal_generator.py` | 41 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/registry.py` | 99 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 13 | AST_FULL_SCAN |
| `systems/learning/serialization/deserializer.py` | 146 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 14 | AST_FULL_SCAN |
| `systems/learning/serialization/migration.py` | 32 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 1 | AST_FULL_SCAN |
| `systems/learning/serialization/serializer.py` | 36 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/statistics/statistics.py` | 35 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 2 | AST_FULL_SCAN |
| `systems/learning/system.py` | 771 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 44 | AST_FULL_SCAN |
| `systems/learning/validation/validators.py` | 69 | s08_systems_language_learning | VERIFIED_DONE | `modules/s08_systems_language_learning.md` | 12 | AST_FULL_SCAN |

## Slice `s09_systems_long_term_memory_maintenance` — long_term_memory + maintenance (31 files, 5438 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/long_term_memory/__init__.py` | 9 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 0 | AST_FULL_SCAN |
| `systems/long_term_memory/abstraction.py` | 442 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 15 | AST_FULL_SCAN |
| `systems/long_term_memory/bootstrap.py` | 486 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 29 | AST_FULL_SCAN |
| `systems/long_term_memory/exceptions.py` | 27 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 0 | AST_FULL_SCAN |
| `systems/long_term_memory/index/goal_index.py` | 50 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 6 | AST_FULL_SCAN |
| `systems/long_term_memory/index/graph_index.py` | 66 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 5 | AST_FULL_SCAN |
| `systems/long_term_memory/index/identity_index.py` | 67 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 7 | AST_FULL_SCAN |
| `systems/long_term_memory/index/keyword_index.py` | 131 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 11 | AST_FULL_SCAN |
| `systems/long_term_memory/index/temporal_index.py` | 51 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 7 | AST_FULL_SCAN |
| `systems/long_term_memory/index/vector_index.py` | 174 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 8 | AST_FULL_SCAN |
| `systems/long_term_memory/pipeline/acquisition.py` | 512 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 23 | AST_FULL_SCAN |
| `systems/long_term_memory/pipeline/policy.py` | 28 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 0 | AST_FULL_SCAN |
| `systems/long_term_memory/pipeline/retrieval.py` | 256 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 13 | AST_FULL_SCAN |
| `systems/long_term_memory/pipeline/storage.py` | 197 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 22 | AST_FULL_SCAN |
| `systems/long_term_memory/queue/consolidation_queue.py` | 153 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 5 | AST_FULL_SCAN |
| `systems/long_term_memory/store/base.py` | 125 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 0 | AST_FULL_SCAN |
| `systems/long_term_memory/store/embedding.py` | 810 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 42 | AST_FULL_SCAN |
| `systems/long_term_memory/store/episodic.py` | 31 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 3 | AST_FULL_SCAN |
| `systems/long_term_memory/store/identity_history.py` | 31 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 3 | AST_FULL_SCAN |
| `systems/long_term_memory/store/procedural.py` | 31 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 3 | AST_FULL_SCAN |
| `systems/long_term_memory/store/semantic.py` | 31 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 3 | AST_FULL_SCAN |
| `systems/long_term_memory/store/sqlite_engine.py` | 525 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 74 | AST_FULL_SCAN |
| `systems/long_term_memory/system.py` | 453 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 104 | AST_FULL_SCAN |
| `systems/maintenance/__init__.py` | 23 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 0 | AST_FULL_SCAN |
| `systems/maintenance/compression.py` | 85 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 4 | AST_FULL_SCAN |
| `systems/maintenance/curiosity.py` | 161 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 13 | AST_FULL_SCAN |
| `systems/maintenance/dream_engine.py` | 114 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 9 | AST_FULL_SCAN |
| `systems/maintenance/forgetting.py` | 95 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 2 | AST_FULL_SCAN |
| `systems/maintenance/morning_planner.py` | 55 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 2 | AST_FULL_SCAN |
| `systems/maintenance/policy.py` | 142 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 4 | AST_FULL_SCAN |
| `systems/maintenance/reflection.py` | 77 | s09_systems_long_term_memory_maintenance | VERIFIED_DONE | `modules/s09_systems_long_term_memory_maintenance.md` | 4 | AST_FULL_SCAN |

## Slice `s10_systems_metacognition_perception` — metacognition + perception (15 files, 3864 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/metacognition/__init__.py` | 29 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 0 | AST_FULL_SCAN |
| `systems/metacognition/engine.py` | 704 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 96 | AST_FULL_SCAN |
| `systems/metacognition/knowledge_boundary.py` | 353 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 12 | AST_FULL_SCAN |
| `systems/metacognition/models.py` | 236 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 6 | AST_FULL_SCAN |
| `systems/metacognition/policy_adapter.py` | 195 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 1 | AST_FULL_SCAN |
| `systems/metacognition/uncertainty_tracker.py` | 281 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 15 | AST_FULL_SCAN |
| `systems/perception/__init__.py` | 25 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 0 | AST_FULL_SCAN |
| `systems/perception/exceptions.py` | 33 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 0 | AST_FULL_SCAN |
| `systems/perception/pipeline/__init__.py` | 14 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 0 | AST_FULL_SCAN |
| `systems/perception/pipeline/audio.py` | 99 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 3 | AST_FULL_SCAN |
| `systems/perception/pipeline/builder.py` | 416 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 26 | AST_FULL_SCAN |
| `systems/perception/pipeline/face_detector.py` | 86 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 4 | AST_FULL_SCAN |
| `systems/perception/pipeline/fusion.py` | 161 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 6 | AST_FULL_SCAN |
| `systems/perception/pipeline/vision.py` | 184 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 4 | AST_FULL_SCAN |
| `systems/perception/system.py` | 1048 | s10_systems_metacognition_perception | VERIFIED_DONE | `modules/s10_systems_metacognition_perception.md` | 89 | AST_FULL_SCAN |

## Slice `s11_systems_prediction_primitives` — prediction + primitives (28 files, 2959 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/prediction/__init__.py` | 29 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/budget_manager.py` | 21 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 3 | AST_FULL_SCAN |
| `systems/prediction/cache.py` | 53 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 4 | AST_FULL_SCAN |
| `systems/prediction/confidence_engine.py` | 24 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/episodic_simulator.py` | 235 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 3 | AST_FULL_SCAN |
| `systems/prediction/exceptions.py` | 11 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/history.py` | 33 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 3 | AST_FULL_SCAN |
| `systems/prediction/hooks_registry.py` | 73 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 12 | AST_FULL_SCAN |
| `systems/prediction/interfaces.py` | 225 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/models.py` | 235 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 5 | AST_FULL_SCAN |
| `systems/prediction/pipeline.py` | 118 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 8 | AST_FULL_SCAN |
| `systems/prediction/predictors/__init__.py` | 4 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/predictors/base.py` | 5 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/predictors/device.py` | 59 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 7 | AST_FULL_SCAN |
| `systems/prediction/predictors/environment.py` | 50 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 7 | AST_FULL_SCAN |
| `systems/prediction/predictors/human.py` | 555 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 33 | AST_FULL_SCAN |
| `systems/prediction/predictors/motion.py` | 135 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 9 | AST_FULL_SCAN |
| `systems/prediction/predictors/registry.py` | 27 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 1 | AST_FULL_SCAN |
| `systems/prediction/predictors/relationship.py` | 122 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 9 | AST_FULL_SCAN |
| `systems/prediction/predictors/state.py` | 86 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 8 | AST_FULL_SCAN |
| `systems/prediction/queue_manager.py` | 137 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 9 | AST_FULL_SCAN |
| `systems/prediction/statistics.py` | 67 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 4 | AST_FULL_SCAN |
| `systems/prediction/system.py` | 432 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 76 | AST_FULL_SCAN |
| `systems/prediction/theory_of_mind/__init__.py` | 10 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |
| `systems/prediction/theory_of_mind/belief_tracker.py` | 60 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 3 | AST_FULL_SCAN |
| `systems/prediction/timeline_builder.py` | 24 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 2 | AST_FULL_SCAN |
| `systems/prediction/validation_engine.py` | 113 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 1 | AST_FULL_SCAN |
| `systems/primitives/__init__.py` | 16 | s11_systems_prediction_primitives | VERIFIED_DONE | `modules/s11_systems_prediction_primitives.md` | 0 | AST_FULL_SCAN |

## Slice `s12_systems_self_modification_value` — self_modification + value (37 files, 3388 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/self_modification/__init__.py` | 21 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/self_modification/constitutional_clamps.py` | 112 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/self_modification/evolution_engine.py` | 873 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 43 | AST_FULL_SCAN |
| `systems/value/__init__.py` | 6 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/abstractions/generic_budget.py` | 44 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 4 | AST_FULL_SCAN |
| `systems/value/abstractions/generic_hook.py` | 51 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 8 | AST_FULL_SCAN |
| `systems/value/abstractions/generic_preference.py` | 16 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 1 | AST_FULL_SCAN |
| `systems/value/abstractions/generic_stats.py` | 36 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 2 | AST_FULL_SCAN |
| `systems/value/abstractions/history_backend.py` | 46 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 4 | AST_FULL_SCAN |
| `systems/value/budget/budget_manager.py` | 119 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 11 | AST_FULL_SCAN |
| `systems/value/budget/estimator.py` | 32 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/config.py` | 30 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/constraints/hard_constraints.py` | 123 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/constraints/soft_constraints.py` | 22 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/constraints/validation.py` | 16 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 4 | AST_FULL_SCAN |
| `systems/value/evaluation/aggregation.py` | 17 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/evaluation/evaluator.py` | 198 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 23 | AST_FULL_SCAN |
| `systems/value/evaluation/executor.py` | 146 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 10 | AST_FULL_SCAN |
| `systems/value/evaluation/normalization.py` | 10 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 1 | AST_FULL_SCAN |
| `systems/value/evaluation/scoring.py` | 11 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 1 | AST_FULL_SCAN |
| `systems/value/evaluation/weighting.py` | 86 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 4 | AST_FULL_SCAN |
| `systems/value/exceptions.py` | 15 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/factory.py` | 75 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 41 | AST_FULL_SCAN |
| `systems/value/history/backends.py` | 247 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 36 | AST_FULL_SCAN |
| `systems/value/history/history.py` | 22 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 10 | AST_FULL_SCAN |
| `systems/value/hooks/hooks_registry.py` | 135 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 12 | AST_FULL_SCAN |
| `systems/value/interfaces.py` | 97 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/models.py` | 93 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/preferences/preference_model.py` | 54 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 1 | AST_FULL_SCAN |
| `systems/value/registry.py` | 28 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 3 | AST_FULL_SCAN |
| `systems/value/risk/analyzer.py` | 33 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 6 | AST_FULL_SCAN |
| `systems/value/risk/safety.py` | 22 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 1 | AST_FULL_SCAN |
| `systems/value/risk/uncertainty.py` | 20 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 0 | AST_FULL_SCAN |
| `systems/value/statistics/statistics.py` | 65 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 4 | AST_FULL_SCAN |
| `systems/value/system.py` | 366 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 27 | AST_FULL_SCAN |
| `systems/value/tradeoff/analyzer.py` | 86 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 3 | AST_FULL_SCAN |
| `systems/value/tradeoff/comparator.py` | 15 | s12_systems_self_modification_value | VERIFIED_DONE | `modules/s12_systems_self_modification_value.md` | 2 | AST_FULL_SCAN |

## Slice `s13_systems_working_memory_world_model` — working_memory + world_model (43 files, 3249 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `systems/working_memory/__init__.py` | 28 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/working_memory/decay.py` | 24 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 2 | AST_FULL_SCAN |
| `systems/working_memory/exceptions.py` | 33 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/working_memory/policy.py` | 123 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 13 | AST_FULL_SCAN |
| `systems/working_memory/registry.py` | 170 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 22 | AST_FULL_SCAN |
| `systems/working_memory/system.py` | 353 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 56 | AST_FULL_SCAN |
| `systems/world_model/__init__.py` | 7 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/context/__init__.py` | 1 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/context/device_context.py` | 41 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 5 | AST_FULL_SCAN |
| `systems/world_model/context/manager.py` | 35 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 4 | AST_FULL_SCAN |
| `systems/world_model/exceptions.py` | 11 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/belief.py` | 51 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 2 | AST_FULL_SCAN |
| `systems/world_model/graph/core_graph.py` | 197 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 102 | AST_FULL_SCAN |
| `systems/world_model/graph/entity_store.py` | 42 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/graph_lock.py` | 50 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/indexes/__init__.py` | 1 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/indexes/context_index.py` | 33 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/indexes/entity_index.py` | 48 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/indexes/relationship_index.py` | 24 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/graph/indexes/spatial_index.py` | 60 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 5 | AST_FULL_SCAN |
| `systems/world_model/graph/indexes/temporal_index.py` | 51 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 3 | AST_FULL_SCAN |
| `systems/world_model/graph/relationship_store.py` | 105 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 2 | AST_FULL_SCAN |
| `systems/world_model/graph/spatial.py` | 70 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 3 | AST_FULL_SCAN |
| `systems/world_model/graph/temporal.py` | 41 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 2 | AST_FULL_SCAN |
| `systems/world_model/hooks_registry.py` | 28 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 3 | AST_FULL_SCAN |
| `systems/world_model/pipeline/conflict/__init__.py` | 1 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/pipeline/conflict/confidence.py` | 24 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 2 | AST_FULL_SCAN |
| `systems/world_model/pipeline/conflict/resolver.py` | 45 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 3 | AST_FULL_SCAN |
| `systems/world_model/pipeline/conflict/rule_engine.py` | 70 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 1 | AST_FULL_SCAN |
| `systems/world_model/pipeline/delta_pipeline.py` | 175 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 11 | AST_FULL_SCAN |
| `systems/world_model/pipeline/ingestion.py` | 95 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 4 | AST_FULL_SCAN |
| `systems/world_model/pipeline/resolution.py` | 141 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 7 | AST_FULL_SCAN |
| `systems/world_model/pipeline/sync.py` | 4 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/pipeline/transactions/__init__.py` | 1 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/pipeline/transactions/rollback.py` | 26 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/pipeline/transactions/transaction_manager.py` | 144 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 3 | AST_FULL_SCAN |
| `systems/world_model/pipeline/transactions/version_manager.py` | 38 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 2 | AST_FULL_SCAN |
| `systems/world_model/query/__init__.py` | 1 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 0 | AST_FULL_SCAN |
| `systems/world_model/query/cache.py` | 134 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 5 | AST_FULL_SCAN |
| `systems/world_model/query/executor.py` | 85 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 1 | AST_FULL_SCAN |
| `systems/world_model/query/optimizer.py` | 35 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 1 | AST_FULL_SCAN |
| `systems/world_model/query/planner.py` | 61 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 1 | AST_FULL_SCAN |
| `systems/world_model/system.py` | 542 | s13_systems_working_memory_world_model | VERIFIED_DONE | `modules/s13_systems_working_memory_world_model.md` | 110 | MANUAL+AST |

## Slice `s14_runtime_core` — Runtime core (7 files, 554 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `Runtime/__init__.py` | 1 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 0 | AST_FULL_SCAN |
| `Runtime/api.py` | 225 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 26 | MANUAL+AST |
| `Runtime/lifecycle/recovery_sequence.py` | 256 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 7 | AST_FULL_SCAN |
| `Runtime/lifecycle/shutdown_sequence.py` | 34 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 1 | AST_FULL_SCAN |
| `Runtime/lifecycle/sleep_models.py` | 20 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 0 | AST_FULL_SCAN |
| `Runtime/lifecycle/state.py` | 10 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 0 | AST_FULL_SCAN |
| `Runtime/lifecycle/state_enums.py` | 8 | s14_runtime_core | VERIFIED_DONE | `modules/s14_runtime_core.md` | 0 | AST_FULL_SCAN |

## Slice `s15_runtime_organs` — Runtime organs (129 files, 16574 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `Runtime/core/adapters/__init__.py` | 7 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/adapters/adapter.py` | 82 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/adapters/adapter_builder.py` | 120 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/core/adapters/adapter_factory.py` | 44 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/adapter_manager.py` | 117 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 20 | AST_FULL_SCAN |
| `Runtime/core/adapters/adapter_registry.py` | 73 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 11 | AST_FULL_SCAN |
| `Runtime/core/adapters/adapter_resolver.py` | 72 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 19 | AST_FULL_SCAN |
| `Runtime/core/adapters/base_adapter.py` | 141 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 9 | AST_FULL_SCAN |
| `Runtime/core/adapters/battery_adapter.py` | 26 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/core/adapters/bluetooth_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/camera_adapter.py` | 37 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/core/adapters/display_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/ethernet_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/gpio_adapter.py` | 20 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/core/adapters/gps_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/gpu_adapter.py` | 26 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 4 | AST_FULL_SCAN |
| `Runtime/core/adapters/keyboard_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/microphone_adapter.py` | 31 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/core/adapters/mouse_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/network_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/serial_adapter.py` | 29 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/core/adapters/speaker_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/storage_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/touchscreen_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/usb_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/adapters/wifi_adapter.py` | 14 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/bootstrap.py` | 677 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 71 | AST_FULL_SCAN |
| `Runtime/core/capability_registry.py` | 7 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/checksum_manifest.json` | 67 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/core/config.py` | 107 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/core/context.py` | 329 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 54 | AST_FULL_SCAN |
| `Runtime/core/device.py` | 81 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/device_builder.py` | 81 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/device_discovery.py` | 46 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/device_manager.py` | 149 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 20 | AST_FULL_SCAN |
| `Runtime/core/device_watcher.py` | 116 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 11 | AST_FULL_SCAN |
| `Runtime/core/driver.py` | 33 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/driver_inspector.py` | 66 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 4 | AST_FULL_SCAN |
| `Runtime/core/driver_manager.py` | 148 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 25 | AST_FULL_SCAN |
| `Runtime/core/driver_resolver.py` | 95 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 4 | AST_FULL_SCAN |
| `Runtime/core/environment_scanner.py` | 131 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/events/__init__.py` | 2 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/events/dispatcher.py` | 3 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/events/models.py` | 22 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/events/publisher.py` | 3 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/events/subscriber.py` | 3 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/exceptions.py` | 27 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/__init__.py` | 123 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 7 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/android.py` | 197 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 16 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/docker.py` | 53 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/linux.py` | 263 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 11 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/macos.py` | 176 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 9 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/ros.py` | 223 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 18 | AST_FULL_SCAN |
| `Runtime/core/hardware_discovery/windows.py` | 321 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 12 | AST_FULL_SCAN |
| `Runtime/core/identity.py` | 366 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 10 | AST_FULL_SCAN |
| `Runtime/core/identity_store.json` | 8 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/core/models.py` | 125 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/profile_resolver.py` | 91 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/registry/__init__.py` | 1 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/core/registry/base_registry.py` | 103 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 10 | AST_FULL_SCAN |
| `Runtime/core/registry/capability_registry.py` | 454 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 25 | AST_FULL_SCAN |
| `Runtime/core/registry/device_registry.py` | 67 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 11 | AST_FULL_SCAN |
| `Runtime/core/registry/driver_registry.py` | 42 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 6 | AST_FULL_SCAN |
| `Runtime/core/registry/profile_registry.py` | 13 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/core/resource_monitor.py` | 124 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/core/service.py` | 337 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 34 | AST_FULL_SCAN |
| `Runtime/core/state_machine.py` | 34 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/__init__.py` | 1 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/ear/__init__.py` | 12 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/ear/acoustic_entity_tracker.py` | 285 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 13 | AST_FULL_SCAN |
| `Runtime/organs/ear/auditory_recorder.py` | 140 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/ear/calibration.py` | 50 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/organs/ear/cochlea.py` | 123 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/organs/ear/ear_interfaces.py` | 159 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/ear/ear_models.py` | 42 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/ear/localization.py` | 125 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/organs/ear/physics.py` | 73 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/organs/ear/stt_adapter.py` | 136 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/ear/system.py` | 388 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 30 | AST_FULL_SCAN |
| `Runtime/organs/eye/__init__.py` | 34 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/eye/cortex.py` | 65 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/bindings/python_bindings.cpp` | 381 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/include/estimation.h` | 97 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/include/optics.h` | 26 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/include/retina.h` | 186 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/src/estimation.cpp` | 294 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/src/optics.cpp` | 57 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/cpp/src/retina.cpp` | 744 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/eye/depth_adapter.py` | 102 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/organs/eye/detection_adapter.py` | 711 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 38 | AST_FULL_SCAN |
| `Runtime/organs/eye/estimation.py` | 235 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 11 | AST_FULL_SCAN |
| `Runtime/organs/eye/evidence.py` | 92 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 2 | AST_FULL_SCAN |
| `Runtime/organs/eye/eye_interfaces.py` | 90 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/eye/interface_organ.py` | 109 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 6 | AST_FULL_SCAN |
| `Runtime/organs/eye/models/confidence_vector.py` | 12 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/eye/models/eye_models.py` | 401 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/organs/eye/optics.py` | 91 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 6 | AST_FULL_SCAN |
| `Runtime/organs/eye/representation.py` | 333 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 20 | AST_FULL_SCAN |
| `Runtime/organs/eye/retina.py` | 863 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 28 | AST_FULL_SCAN |
| `Runtime/organs/eye/sensory_recorder.py` | 153 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 10 | AST_FULL_SCAN |
| `Runtime/organs/eye/system.py` | 757 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 63 | AST_FULL_SCAN |
| `Runtime/organs/eye/tracking_adapter.py` | 179 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 7 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/action_mapper.py` | 121 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 7 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/__init__.py` | 4 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/actuator_manager.py` | 218 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 13 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/base.py` | 32 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/capability_registry.py` | 48 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 4 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/interfaces.py` | 48 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/keyboard.py` | 191 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/motor_queue.py` | 152 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 7 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/mouse.py` | 242 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/screen.py` | 28 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/session.py` | 88 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 3 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/speaker.py` | 29 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/actuators/touch.py` | 58 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 4 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/execution_journal.py` | 87 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 5 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/interfaces.py` | 69 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/manipulator_models.py` | 30 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/organ.py` | 8 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/system.py` | 269 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 24 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/trajectory_engine.py` | 75 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/manipulator/verification_engine.py` | 93 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 4 | AST_FULL_SCAN |
| `Runtime/organs/mouth/__init__.py` | 34 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/mouth/communication_memory.py` | 45 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 1 | AST_FULL_SCAN |
| `Runtime/organs/mouth/mouth_interfaces.py` | 111 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/mouth/mouth_models.py` | 94 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 0 | AST_FULL_SCAN |
| `Runtime/organs/mouth/speaker_dispatcher.py` | 140 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 7 | AST_FULL_SCAN |
| `Runtime/organs/mouth/system.py` | 248 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 39 | AST_FULL_SCAN |
| `Runtime/organs/mouth/vocalizer.py` | 159 | s15_runtime_organs | VERIFIED_DONE | `modules/s15_runtime_organs.md` | 7 | AST_FULL_SCAN |

## Slice `s16_runtime_services_supervisors` — Runtime services/supervisors (119 files, 16141 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `Runtime/bodies/__init__.py` | 6 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/bodies/android_body.py` | 75 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/bodies/base_body.py` | 118 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 6 | AST_FULL_SCAN |
| `Runtime/bodies/laptop_body.py` | 18 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/config.json` | 12 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/connector/__init__.py` | 17 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/connector/runtime_connector_bridge.py` | 233 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 11 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470622.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470636.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470649.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470662.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470675.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470688.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470701.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470715.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470728.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470741.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470755.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470768.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470782.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470796.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470809.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470823.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470836.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470849.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470862.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/diagnostics_reports/report_1790722470876.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/drivers/__init__.py` | 17 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/drivers/android_driver.py` | 150 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 10 | AST_FULL_SCAN |
| `Runtime/drivers/audio_driver.py` | 327 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 30 | AST_FULL_SCAN |
| `Runtime/drivers/base.py` | 39 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/drivers/camera_driver.py` | 71 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/drivers/input_driver.py` | 31 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 4 | AST_FULL_SCAN |
| `Runtime/drivers/screen/__init__.py` | 3 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/drivers/screen/pil_driver.py` | 275 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 15 | AST_FULL_SCAN |
| `Runtime/maintenance/__init__.py` | 26 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/maintenance/background_queue.py` | 41 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/maintenance/device_sleep.py` | 44 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 5 | AST_FULL_SCAN |
| `Runtime/maintenance/organ_sleep.py` | 69 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 7 | AST_FULL_SCAN |
| `Runtime/maintenance/report.py` | 76 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/maintenance/scheduler.py` | 88 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/maintenance/state_machine.py` | 78 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/maintenance/supervisor.py` | 84 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 10 | AST_FULL_SCAN |
| `Runtime/maintenance/wake_protocol.py` | 85 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/managers/adapter_manager.py` | 26 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/managers/body_manager.py` | 81 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 4 | AST_FULL_SCAN |
| `Runtime/managers/organ_manager.py` | 62 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/network/ws_server.py` | 1219 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 89 | AST_FULL_SCAN |
| `Runtime/platform/android_api.py` | 121 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 4 | AST_FULL_SCAN |
| `Runtime/platform/cpp/include/device_listener.h` | 13 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/platform/cpp/src/device_listener.cpp` | 94 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/platform/docker_api.py` | 28 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/platform/ios_api.py` | 17 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/platform/linux_api.py` | 31 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/platform/macos_api.py` | 26 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/platform/ros_api.py` | 19 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/platform/windows_api.py` | 56 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/plugins/adapters/plugin.json` | 13 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/android_phone.json` | 14 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/android_tablet.json` | 14 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/cloud_vm.json` | 10 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/docker.json` | 12 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/drone.json` | 12 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/gaming_laptop.json` | 15 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/jetson.json` | 13 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/mini_pc.json` | 12 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/raspberry_pi.json` | 13 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/robot.json` | 13 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/profiles/windows_laptop.json` | 17 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/protocol/protocol_handler.py` | 145 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/__init__.py` | 7 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/runtime_verification/base_test.py` | 110 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/runtime_verification/docs_verification.py` | 85 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 0 | AST_FULL_SCAN |
| `Runtime/runtime_verification/registry.py` | 15 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_08-06-29.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_09-53-05.json` | 8 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_09-53-26.json` | 403 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_09-56-10.json` | 385 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_10-29-14.json` | 387 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_10-30-19.json` | 387 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_10-43-19.json` | 387 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_10-50-10.json` | 387 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_11-01-14.json` | 372 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_11-02-15.json` | 388 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_11-07-43.json` | 388 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_11-14-43.json` | 388 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-08-24_11-21-11.json` | 388 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/report_2026-12-12_02-19-51.json` | 395 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/reports/summary.json` | 7 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/runtime_verification/runner.py` | 242 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/runtime_verification/runtime_freeze_validation.py` | 101 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_adapter_manager.py` | 277 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 38 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_device_discovery.py` | 158 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 26 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_device_manager.py` | 427 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 75 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_eye_organ_forensics.py` | 711 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 146 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_foundation.py` | 386 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 26 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_identity.py` | 281 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 28 | AST_FULL_SCAN |
| `Runtime/runtime_verification/test_reality_preservation.py` | 244 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 25 | AST_FULL_SCAN |
| `Runtime/schemas/ack.json` | 16 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/body_info.json` | 16 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/capability_info.json` | 16 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/command.json` | 16 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/device_info.json` | 20 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/health.json` | 16 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/heartbeat.json` | 28 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/runtime_registration.json` | 28 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/schemas/telemetry.json` | 20 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 1 | AST_FULL_SCAN |
| `Runtime/services/diagnostics.py` | 114 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/services/telemetry.py` | 33 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/services/update_manager.py` | 33 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 3 | AST_FULL_SCAN |
| `Runtime/tools/boundary_concurrency_forensic_engine.py` | 388 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 38 | AST_FULL_SCAN |
| `Runtime/tools/build_checksum_manifest.py` | 58 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 2 | AST_FULL_SCAN |
| `Runtime/tools/ear_forensic_engine.py` | 565 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 138 | AST_FULL_SCAN |
| `Runtime/tools/eye_forensic_engine.py` | 574 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 126 | AST_FULL_SCAN |
| `Runtime/tools/manipulator_all_actions_proof.py` | 282 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 87 | AST_FULL_SCAN |
| `Runtime/tools/manipulator_forensic_engine.py` | 694 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 131 | AST_FULL_SCAN |
| `Runtime/tools/motor_action_proof.py` | 130 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 11 | AST_FULL_SCAN |
| `Runtime/tools/mouth_forensic_engine.py` | 472 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 132 | AST_FULL_SCAN |
| `Runtime/tools/runtime_forensic_engine.py` | 661 | s16_runtime_services_supervisors | VERIFIED_DONE | `modules/s16_runtime_services_supervisors.md` | 164 | AST_FULL_SCAN |

## Slice `s17_connector_core` — Connector core (20 files, 1942 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `Connector/__init__.py` | 6 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 0 | AST_FULL_SCAN |
| `Connector/body_manager.py` | 90 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 3 | AST_FULL_SCAN |
| `Connector/bridge_guard.py` | 60 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 1 | AST_FULL_SCAN |
| `Connector/capability_negotiation.py` | 59 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 2 | AST_FULL_SCAN |
| `Connector/command_router.py` | 157 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 5 | AST_FULL_SCAN |
| `Connector/compatibility.py` | 62 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 0 | AST_FULL_SCAN |
| `Connector/config_manager.py` | 29 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 2 | AST_FULL_SCAN |
| `Connector/connector_event_bus.py` | 178 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 11 | MANUAL+AST |
| `Connector/discovery_manager.py` | 68 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 3 | AST_FULL_SCAN |
| `Connector/health_manager.py` | 115 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 5 | AST_FULL_SCAN |
| `Connector/identity_system.py` | 27 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 1 | AST_FULL_SCAN |
| `Connector/organ_memory.py` | 68 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 4 | AST_FULL_SCAN |
| `Connector/organ_registry.py` | 86 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 7 | AST_FULL_SCAN |
| `Connector/plugin_loader.py` | 25 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 1 | AST_FULL_SCAN |
| `Connector/sandbox_body_agent.py` | 529 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 27 | AST_FULL_SCAN |
| `Connector/security.py` | 165 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 6 | AST_FULL_SCAN |
| `Connector/telemetry_manager.py` | 40 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 1 | AST_FULL_SCAN |
| `Connector/time_sync_manager.py` | 39 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 0 | AST_FULL_SCAN |
| `Connector/version_manager.py` | 27 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 0 | AST_FULL_SCAN |
| `Connector/watchdog.py` | 112 | s17_connector_core | VERIFIED_DONE | `modules/s17_connector_core.md` | 2 | AST_FULL_SCAN |

## Slice `s18_connector_body_adapters` — Connector body/adapters (66 files, 5213 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `Connector/actuators/__init__.py` | 34 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/actuator_manager.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/base.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/capability_registry.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/execution_journal.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/interfaces.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/keyboard.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/motor_queue.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/mouse.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/screen.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/session.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/speaker.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/touch.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/trajectory_engine.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/actuators/verification_engine.py` | 94 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 4 | AST_FULL_SCAN |
| `Connector/adapters/__init__.py` | 19 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/adapters/android_connector_adapter.py` | 204 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 16 | AST_FULL_SCAN |
| `Connector/adapters/audio.py` | 397 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 26 | AST_FULL_SCAN |
| `Connector/adapters/audio_connector_adapter.py` | 95 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 19 | AST_FULL_SCAN |
| `Connector/adapters/base.py` | 303 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 7 | AST_FULL_SCAN |
| `Connector/adapters/camera.py` | 318 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 22 | AST_FULL_SCAN |
| `Connector/adapters/clipboard.py` | 119 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 3 | AST_FULL_SCAN |
| `Connector/adapters/cpp/include/input_hooks.h` | 13 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/adapters/cpp/src/input_hooks.cpp` | 147 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/adapters/dispatcher.py` | 60 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 5 | AST_FULL_SCAN |
| `Connector/adapters/file_system.py` | 128 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 3 | AST_FULL_SCAN |
| `Connector/adapters/input_hooks.py` | 130 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 3 | AST_FULL_SCAN |
| `Connector/adapters/screen.py` | 471 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 18 | AST_FULL_SCAN |
| `Connector/adapters/window_state.py` | 135 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 3 | AST_FULL_SCAN |
| `Connector/android_companion_project/assets/behavior-report.json` | 5 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/android_companion_project/assets/permissions.json` | 7 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/diagnostics/crash_report.py` | 25 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 2 | AST_FULL_SCAN |
| `Connector/diagnostics/health_report.py` | 24 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/diagnostics/latency_report.py` | 21 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/diagnostics/performance_report.py` | 23 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/drivers/base.py` | 44 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/verification/__init__.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/verification/connector_actuator_validation.py` | 60 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 8 | AST_FULL_SCAN |
| `Connector/verification/connector_adapter_validation.py` | 67 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 4 | AST_FULL_SCAN |
| `Connector/verification/connector_api_validation.py` | 63 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 5 | AST_FULL_SCAN |
| `Connector/verification/connector_architecture_validation.py` | 95 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 16 | AST_FULL_SCAN |
| `Connector/verification/connector_boundary_validation.py` | 93 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 5 | AST_FULL_SCAN |
| `Connector/verification/connector_capability_validation.py` | 80 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 12 | AST_FULL_SCAN |
| `Connector/verification/connector_command_router_validation.py` | 85 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 13 | AST_FULL_SCAN |
| `Connector/verification/connector_compatibility_validation.py` | 61 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 8 | AST_FULL_SCAN |
| `Connector/verification/connector_constitution_validation.py` | 68 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 4 | AST_FULL_SCAN |
| `Connector/verification/connector_device_validation.py` | 74 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 12 | AST_FULL_SCAN |
| `Connector/verification/connector_driver_validation.py` | 63 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 4 | AST_FULL_SCAN |
| `Connector/verification/connector_event_bus_validation.py` | 94 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 23 | AST_FULL_SCAN |
| `Connector/verification/connector_freeze_validation.py` | 103 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 7 | AST_FULL_SCAN |
| `Connector/verification/connector_multi_body_validation.py` | 79 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 10 | AST_FULL_SCAN |
| `Connector/verification/connector_organ_memory_validation.py` | 82 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 8 | AST_FULL_SCAN |
| `Connector/verification/connector_performance_validation.py` | 99 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 20 | AST_FULL_SCAN |
| `Connector/verification/connector_recovery_validation.py` | 71 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 10 | AST_FULL_SCAN |
| `Connector/verification/connector_release_certification.py` | 43 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/verification/connector_security_validation.py` | 64 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 10 | AST_FULL_SCAN |
| `Connector/verification/connector_sensor_validation.py` | 120 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 11 | AST_FULL_SCAN |
| `Connector/verification/connector_stress_validation.py` | 78 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 12 | AST_FULL_SCAN |
| `Connector/verification/connector_thread_safety_validation.py` | 141 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 24 | AST_FULL_SCAN |
| `Connector/verification/connector_time_sync_validation.py` | 71 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 11 | AST_FULL_SCAN |
| `Connector/verification/connector_watchdog_validation.py` | 79 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 9 | AST_FULL_SCAN |
| `Connector/verification/core/__init__.py` | 3 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/verification/core/base_test.py` | 114 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 4 | AST_FULL_SCAN |
| `Connector/verification/core/registry.py` | 16 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |
| `Connector/verification/core/result.py` | 14 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 0 | AST_FULL_SCAN |
| `Connector/verification/core/runner.py` | 275 | s18_connector_body_adapters | VERIFIED_DONE | `modules/s18_connector_body_adapters.md` | 1 | AST_FULL_SCAN |

## Slice `s19_config_observatory` — config + observatory (16 files, 3340 lines)

| File | Lines | Slice | Status | Audit_File | Edge_Count | Read_Method |
|---|---|---|---|---|---|---|
| `config/api_keys.json` | 26 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/cognition.yaml` | 47 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/epistemology.yaml` | 134 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/human_goals.yaml` | 105 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/learning_constitution.yaml` | 42 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/manifest.yaml` | 24 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/ontology.yaml` | 633 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/physical_priors.yaml` | 80 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `config/ultron_constitution/self_model.yaml` | 99 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `forensic_report.json` | 82 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |
| `observatory/backend/server.py` | 348 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 40 | AST_FULL_SCAN |
| `observatory/backend/telemetry_tap.py` | 1017 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 11 | AST_FULL_SCAN |
| `observatory/backend/test_observatory_backend.py` | 225 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 47 | AST_FULL_SCAN |
| `observatory/backend/test_observatory_performance.py` | 128 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 17 | AST_FULL_SCAN |
| `observatory/backend/test_what_ultron_sees.py` | 344 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 100 | AST_FULL_SCAN |
| `result.json` | 6 | s19_config_observatory | VERIFIED_DONE | `modules/s19_config_observatory.md` | 1 | AST_FULL_SCAN |

## Totals (script-produced by `tools/11_headlines.py`)

| Metric | Value |
|---|---|
| In-scope files | 832 |
| In-scope lines | 113,983 |
| Total callables (all defs) | 4,254 |
| Callables LIVE_WIRED | 1,383 |
| Callables CONDITIONAL | 385 |
| Callables DEAD_OR_ORPHAN | 2,486 |
| Ledger rows | 8,394 |
| Ledger rows LIVE_WIRED | 4,809 |
| Ledger rows CONDITIONAL | 1,715 |
| Ledger rows DEAD_OR_ORPHAN | 1,870 |
| Unique wires | 6,845 |
| Unique live/conditional arcs | 5,096 |
| Callables incl. nested defs | 4,343 |
| Unified graph signal lines | 6,845 |
| Module reports | 21 |
| Module report lines | 54,928 |
| Mermaid graphs in module reports | 853 |
| Orphan published events | 11 |
| Orphan subscribed events | 3 |
| Event topics published | 16 |
| Event topics subscribed | 8 |
| Modules with no wire | 146 |
| Modules with no incoming wire | 207 |
| Ledger rows attributed to these files | 8,394 |
| Files left unread (PENDING state count) | 0 |
| Files mid-audit (IN_PROGRESS state count) | 0 |
| VERIFIED_DONE | 832 |

### Out-of-scope trees (not read, stated for honesty)

`scratch/` (52 files), `MASTER_DYNAMIC_VALIDATION/` (149), `forensic_tests/` (15), `dev_chat_console/`, `ultron voice/`, `frontend/`, `build/`, `transparent ui/`, `ultron_2050_cosmic_ui/`, `do not read this ui hai sb/`, `Connector/sandbox_py/`, `models/weights/`, `.venv/`, `__pycache__/`, `.pytest_cache/` — excluded by the system prompt's exclusion list or by scope definition.
